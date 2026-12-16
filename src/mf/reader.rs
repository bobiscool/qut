use super::*;

pub unsafe fn attributes() -> Result<IMFAttributes> {
    let mut attr = None;
    MFCreateAttributes(&mut attr, 2)?;
    attr.ok_or_else(|| err("missing MF attributes"))
}
pub unsafe fn open(file: &str) -> Result<IMFSourceReader> {
    let a = attributes()?;
    a.SetUINT32(&MF_SOURCE_READER_ENABLE_VIDEO_PROCESSING, 1)?;
    MFCreateSourceReaderFromURL(&path(file), &a)
}
fn unpack(v: u64) -> (u32, u32) {
    ((v >> 32) as u32, v as u32)
}
unsafe fn codec(t: Option<&IMFMediaType>) -> Option<&'static str> {
    let sub = t?.GetGUID(&MF_MT_SUBTYPE).ok()?;
    Some(if sub == MFVideoFormat_H264 {
        "h264"
    } else if sub == MFVideoFormat_HEVC {
        "hevc"
    } else if sub == MFAudioFormat_AAC {
        "aac"
    } else if sub == MFAudioFormat_PCM {
        "pcm"
    } else if sub == MFAudioFormat_MP3 {
        "mp3"
    } else {
        "unknown"
    })
}
pub unsafe fn metadata(r: &IMFSourceReader) -> Result<Value> {
    let v = r.GetNativeMediaType(VIDEO, 0).ok();
    let a = r.GetNativeMediaType(AUDIO, 0).ok();
    if v.is_none() && a.is_none() {
        return Err(err("no video or audio track"));
    }
    let duration =
        r.GetPresentationAttribute(MF_SOURCE_READER_MEDIASOURCE.0 as u32, &MF_PD_DURATION)?;
    let seconds = u64::try_from(&duration)? as f64 / SECOND as f64;
    let mut size = (0, 0);
    let mut fps = 0.;
    if let Some(t) = &v {
        size = unpack(t.GetUINT64(&MF_MT_FRAME_SIZE)?);
        if matches!(t.GetUINT32(&MF_MT_VIDEO_ROTATION), Ok(90 | 270)) {
            size = (size.1, size.0);
        }
        let (n, d) = unpack(t.GetUINT64(&MF_MT_FRAME_RATE).unwrap_or(0));
        fps = if n == 0 || d == 0 {
            30.
        } else {
            n as f64 / d as f64
        };
    }
    Ok(
        json!({"width":size.0,"height":size.1,"source_fps":fps,"seconds":seconds,
      "video":v.is_some(),"audio":a.is_some(),"video_codec":codec(v.as_ref()),"audio_codec":codec(a.as_ref())}),
    )
}
unsafe fn select(r: &IMFSourceReader, stream: u32, time: i64) -> Result<IMFMediaType> {
    r.SetStreamSelection(MF_SOURCE_READER_ALL_STREAMS.0 as u32, false)?;
    r.SetStreamSelection(stream, true)?;
    let t = MFCreateMediaType()?;
    if stream == VIDEO {
        t.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Video)?;
        t.SetGUID(&MF_MT_SUBTYPE, &MFVideoFormat_RGB32)?;
    } else {
        t.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Audio)?;
        t.SetGUID(&MF_MT_SUBTYPE, &MFAudioFormat_PCM)?;
        t.SetUINT32(&MF_MT_AUDIO_BITS_PER_SAMPLE, 16)?;
    }
    r.SetCurrentMediaType(stream, None, &t)?;
    if time > 0 {
        r.SetCurrentPosition(&GUID::zeroed(), &PROPVARIANT::from(time))?;
    }
    r.GetCurrentMediaType(stream)
}
unsafe fn next(
    r: &IMFSourceReader,
    stream: u32,
    mut format_changed: impl FnMut(IMFMediaType) -> Result<()>,
) -> Result<Option<(i64, IMFSample)>> {
    loop {
        let (mut flags, mut timestamp, mut sample) = (0, 0, None);
        r.ReadSample(
            stream,
            0,
            None,
            Some(&mut flags),
            Some(&mut timestamp),
            Some(&mut sample),
        )?;
        if flags & MF_SOURCE_READERF_ERROR.0 as u32 != 0 {
            return Err(err("source reader failed while decoding"));
        }
        // The first decoded sample can carry a negotiated stride or format.
        // Process the notification before consuming that same sample.
        if flags & MF_SOURCE_READERF_CURRENTMEDIATYPECHANGED.0 as u32 != 0 {
            format_changed(r.GetCurrentMediaType(stream)?)?;
        }
        if let Some(s) = sample {
            return Ok(Some((timestamp, s)));
        }
        if flags & MF_SOURCE_READERF_ENDOFSTREAM.0 as u32 != 0 {
            return Ok(None);
        }
    }
}
unsafe fn copy(s: &IMFSample) -> Result<Vec<u8>> {
    let buf = s.ConvertToContiguousBuffer()?;
    let (mut ptr, mut len) = (std::ptr::null_mut(), 0);
    buf.Lock(&mut ptr, None, Some(&mut len))?;
    let bytes = if len == 0 {
        Vec::new()
    } else {
        std::slice::from_raw_parts(ptr, len as usize).to_vec()
    };
    buf.Unlock()?;
    Ok(bytes)
}
#[derive(Clone, Copy)]
struct Layout {
    w: u32,
    h: u32,
    stride: i32,
}
impl Layout {
    unsafe fn rgb(ty: &IMFMediaType) -> Result<Self> {
        if ty.GetGUID(&MF_MT_SUBTYPE)? != MFVideoFormat_RGB32 {
            return Err(err("expected RGB32 video"));
        }
        let (w, h) = unpack(ty.GetUINT64(&MF_MT_FRAME_SIZE)?);
        if w == 0 || h == 0 || w > 16384 || h > 16384 {
            return Err(err("invalid decoded dimensions"));
        }
        let stride = ty
            .GetUINT32(&MF_MT_DEFAULT_STRIDE)
            .map(|x| x as i32)
            .unwrap_or(-(w as i32) * 4);
        Ok(Self { w, h, stride })
    }
}

pub struct Video {
    r: IMFSourceReader,
    layout: Layout,
    rotation: u32,
    current: Option<(Bitmap, i64)>,
    pending: Option<(i64, IMFSample, Layout)>,
    done: bool,
}
impl Video {
    pub unsafe fn new(r: IMFSourceReader, t: i64) -> Result<Self> {
        let rotation = r
            .GetNativeMediaType(VIDEO, 0)?
            .GetUINT32(&MF_MT_VIDEO_ROTATION)
            .unwrap_or(0);
        let ty = select(&r, VIDEO, t)?;
        Ok(Self {
            r,
            layout: Layout::rgb(&ty)?,
            rotation,
            current: None,
            pending: None,
            done: false,
        })
    }
    unsafe fn picture(&self, s: &IMFSample, layout: Layout) -> Result<Bitmap> {
        let row = layout.w as usize * 4;
        let mut pixels = vec![0u8; row * layout.h as usize];
        let buf = s.ConvertToContiguousBuffer()?;
        if let Ok(two) = buf.cast::<IMF2DBuffer2>() {
            let (mut top, mut pitch, mut base, mut len) =
                (std::ptr::null_mut(), 0, std::ptr::null_mut(), 0);
            two.Lock2DSize(
                MF2DBuffer_LockFlags_Read,
                &mut top,
                &mut pitch,
                &mut base,
                &mut len,
            )?;
            let result = (|| {
                for (y, line) in pixels.chunks_exact_mut(row).enumerate() {
                    let p = top.wrapping_offset(y as isize * pitch as isize);
                    let offset = (p as usize).wrapping_sub(base as usize);
                    if offset.saturating_add(row) > len as usize {
                        return Err(err("invalid surface stride"));
                    }
                    std::ptr::copy_nonoverlapping(p, line.as_mut_ptr(), row);
                }
                Ok(())
            })();
            two.Unlock2D()?;
            result?;
        } else {
            let bytes = copy(s)?;
            let pitch = layout.stride.unsigned_abs() as usize;
            if pitch < row || pitch * layout.h as usize > bytes.len() {
                return Err(err("truncated RGB frame"));
            }
            for (y, line) in pixels.chunks_exact_mut(row).enumerate() {
                let i = if layout.stride < 0 {
                    layout.h as usize - 1 - y
                } else {
                    y
                };
                line.copy_from_slice(&bytes[i * pitch..i * pitch + row]);
            }
        }
        Bitmap::video(layout.w, layout.h, pixels, self.rotation)
    }
    pub unsafe fn at(&mut self, t: i64) -> Result<(&Bitmap, i64)> {
        // Decode by presentation time, including keyframe preroll after a seek.
        let mut selected = None;
        while !self.done {
            if self.pending.is_none() {
                let layout = &mut self.layout;
                self.pending = next(&self.r, VIDEO, |ty| {
                    *layout = Layout::rgb(&ty)?;
                    Ok(())
                })?
                .map(|(pts, sample)| (pts, sample, *layout));
            }
            let Some((pts, _, _)) = self.pending.as_ref() else {
                self.done = true;
                break;
            };
            if *pts > t + 1 && (selected.is_some() || self.current.is_some()) {
                break;
            }
            selected = self.pending.take();
        }
        if let Some((pts, s, layout)) = selected {
            self.current = Some((self.picture(&s, layout)?, pts));
        }
        let (pic, pts) = self
            .current
            .as_ref()
            .ok_or_else(|| err("empty video range"))?;
        Ok((pic, *pts))
    }
}

pub struct Audio {
    r: IMFSourceReader,
    rate: i64,
    channels: usize,
    start: i64,
    samples: Vec<u8>,
    done: bool,
}
impl Audio {
    pub unsafe fn new(r: IMFSourceReader, t: i64) -> Result<Self> {
        let ty = select(&r, AUDIO, t)?;
        let rate = ty.GetUINT32(&MF_MT_AUDIO_SAMPLES_PER_SECOND)? as i64;
        let channels = ty.GetUINT32(&MF_MT_AUDIO_NUM_CHANNELS)? as usize;
        if rate == 0
            || !(1..=2).contains(&channels)
            || ty.GetUINT32(&MF_MT_AUDIO_BITS_PER_SAMPLE)? != 16
        {
            return Err(err("expected mono or stereo 16-bit PCM"));
        }
        Ok(Self {
            r,
            rate,
            channels,
            start: 0,
            samples: vec![],
            done: false,
        })
    }
    unsafe fn advance(&mut self) -> Result<bool> {
        if self.done {
            return Ok(false);
        }
        let Some((pts, s)) = next(&self.r, AUDIO, |ty| {
            if ty.GetGUID(&MF_MT_SUBTYPE)? != MFAudioFormat_PCM
                || ty.GetUINT32(&MF_MT_AUDIO_BITS_PER_SAMPLE)? != 16
                || ty.GetUINT32(&MF_MT_AUDIO_SAMPLES_PER_SECOND)? as i64 != self.rate
                || ty.GetUINT32(&MF_MT_AUDIO_NUM_CHANNELS)? as usize != self.channels
            {
                return Err(err("incompatible PCM format change"));
            }
            Ok(())
        })?
        else {
            self.done = true;
            return Ok(false);
        };
        self.start = pts;
        self.samples = copy(&s)?;
        Ok(true)
    }
    fn sample(&self, i: usize) -> f32 {
        i16::from_le_bytes([self.samples[2 * i], self.samples[2 * i + 1]]) as f32 / 32768.
    }
    pub unsafe fn at(&mut self, t: i64) -> Result<[f32; 2]> {
        loop {
            if t < self.start {
                return Ok([0.; 2]);
            }
            let pos = (t - self.start) as f64 * self.rate as f64 / SECOND as f64;
            let i = pos.floor() as usize;
            let n = self.samples.len() / (2 * self.channels);
            if i < n {
                return Ok(std::array::from_fn(|ch| {
                    let k = ch.min(self.channels - 1);
                    let a = self.sample(i * self.channels + k);
                    let b = self.sample((i + 1).min(n - 1) * self.channels + k);
                    a + (b - a) * pos.fract() as f32
                }));
            }
            if !self.advance()? {
                return Ok([0.; 2]);
            }
        }
    }
    pub unsafe fn activity(&mut self, seconds: f64, power: f64) -> Result<String> {
        let mut bins = vec![(0f64, 0u64); (seconds * 50.).ceil() as usize];
        while self.advance()? {
            if self.start as f64 >= seconds * SECOND as f64 {
                break;
            }
            for i in 0..self.samples.len() / 2 {
                let t = self.start + (i / self.channels) as i64 * SECOND / self.rate;
                if t < 0 {
                    continue;
                }
                if let Some(b) = bins.get_mut((t / (SECOND / 50)) as usize) {
                    b.0 += (self.sample(i) as f64).powi(2);
                    b.1 += 1;
                }
            }
        }
        Ok(bins
            .into_iter()
            .map(|(sum, n)| {
                if n > 0 && sum >= n as f64 * power {
                    '1'
                } else {
                    '0'
                }
            })
            .collect())
    }
}
