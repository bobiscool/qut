use super::*;

fn pair(a: u32, b: u32) -> u64 {
    (a as u64) << 32 | b as u64
}
unsafe fn video_type(codec: &GUID, w: u32, h: u32, fps: u32) -> Result<IMFMediaType> {
    let ty = MFCreateMediaType()?;
    ty.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Video)?;
    ty.SetGUID(&MF_MT_SUBTYPE, codec)?;
    ty.SetUINT64(&MF_MT_FRAME_SIZE, pair(w, h))?;
    ty.SetUINT64(&MF_MT_FRAME_RATE, pair(fps, 1))?;
    ty.SetUINT64(&MF_MT_PIXEL_ASPECT_RATIO, pair(1, 1))?;
    ty.SetUINT32(&MF_MT_INTERLACE_MODE, MFVideoInterlace_Progressive.0 as u32)?;
    ty.SetUINT32(&MF_MT_YUV_MATRIX, MFVideoTransferMatrix_BT709.0 as u32)?;
    if *codec == MFVideoFormat_NV12 {
        ty.SetUINT32(&MF_MT_DEFAULT_STRIDE, w)?;
        ty.SetUINT32(&MF_MT_SAMPLE_SIZE, w * h * 3 / 2)?;
        ty.SetUINT32(&MF_MT_FIXED_SIZE_SAMPLES, 1)?;
    } else {
        ty.SetUINT32(
            &MF_MT_AVG_BITRATE,
            ((w as u64 * h as u64 * fps as u64 * 16 / 100).clamp(1_200_000, 64_000_000)) as u32,
        )?;
    }
    Ok(ty)
}
unsafe fn audio_type(encoded: bool) -> Result<IMFMediaType> {
    let ty = MFCreateMediaType()?;
    ty.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Audio)?;
    ty.SetGUID(
        &MF_MT_SUBTYPE,
        if encoded {
            &MFAudioFormat_AAC
        } else {
            &MFAudioFormat_PCM
        },
    )?;
    ty.SetUINT32(&MF_MT_AUDIO_SAMPLES_PER_SECOND, RATE as u32)?;
    ty.SetUINT32(&MF_MT_AUDIO_NUM_CHANNELS, 2)?;
    ty.SetUINT32(&MF_MT_AUDIO_BITS_PER_SAMPLE, 16)?;
    ty.SetUINT32(
        &MF_MT_AUDIO_AVG_BYTES_PER_SECOND,
        if encoded { 20000 } else { RATE as u32 * 4 },
    )?;
    if !encoded {
        ty.SetUINT32(&MF_MT_AUDIO_BLOCK_ALIGNMENT, 4)?;
    }
    Ok(ty)
}
unsafe fn write(
    writer: &IMFSinkWriter,
    stream: u32,
    bytes: &[u8],
    start: i64,
    end: i64,
) -> Result<()> {
    let sample = MFCreateSample()?;
    let buffer = MFCreateMemoryBuffer(bytes.len() as u32)?;
    let mut dest = std::ptr::null_mut();
    buffer.Lock(&mut dest, None, None)?;
    std::ptr::copy_nonoverlapping(bytes.as_ptr(), dest, bytes.len());
    buffer.Unlock()?;
    buffer.SetCurrentLength(bytes.len() as u32)?;
    sample.AddBuffer(&buffer)?;
    sample.SetSampleTime(start)?;
    sample.SetSampleDuration(end - start)?;
    writer.WriteSample(stream, &sample)
}

pub(super) unsafe fn render(job: &Value, tracks: &mut [Track<'_>]) -> Result<Value> {
    let p = &job["plan"];
    let (w, h, fps) = (
        int(p, "width") as u32,
        int(p, "height") as u32,
        int(p, "fps"),
    );
    let (first, count) = (int(job, "start"), int(job, "length"));
    let file = string(job, "out");
    let codec = if job["codec"] == "hevc" {
        MFVideoFormat_HEVC
    } else {
        MFVideoFormat_H264
    };
    let writer = MFCreateSinkWriterFromURL(&path(file), None, None)?;
    let video = writer.AddStream(&video_type(&codec, w, h, fps as u32)?)?;
    let sound = tracks
        .iter()
        .any(|t| t.audio && t.at < first + count && t.end > first);
    let audio = if sound {
        Some(writer.AddStream(&audio_type(true)?)?)
    } else {
        None
    };
    writer.SetInputMediaType(
        video,
        &video_type(&MFVideoFormat_NV12, w, h, fps as u32)?,
        None,
    )?;
    if let Some(id) = audio {
        writer.SetInputMediaType(id, &audio_type(false)?, None)?;
    }
    writer.BeginWriting()?;
    let mut canvas = Bitmap::blank(w, h)?;
    let mut nv12 = vec![0; (w * h * 3 / 2) as usize];
    let mut pcm = Vec::new();
    let mut bytes = Vec::new();
    // Derive both clocks from absolute frame boundaries so rounding never accumulates.
    let boundary = |f: i64| (f * RATE + fps / 2) / fps;
    for i in 0..count {
        let f = first + i;
        let a = boundary(f);
        let b = boundary(f + 1);
        pcm.clear();
        pcm.resize((b - a) as usize, [0.; 2]);
        for t in tracks.iter_mut().filter(|t| t.at <= f && f < t.end) {
            t.paint(&mut canvas, f, fps)?;
            t.mix(&mut pcm, a, fps)?;
            if f + 1 == t.end {
                t.decoder = None;
                t.sound = None;
            }
        }
        crate::pixels::to_nv12(canvas.pixels(), w as usize, h as usize, &mut nv12);
        write(
            &writer,
            video,
            &nv12,
            i * SECOND / fps,
            (i + 1) * SECOND / fps,
        )?;
        if let Some(id) = audio {
            bytes.clear();
            for x in pcm.iter().flatten() {
                bytes.extend_from_slice(&((*x * 32768.).round() as i16).to_le_bytes());
            }
            let start = boundary(first);
            write(
                &writer,
                id,
                &bytes,
                (a - start) * SECOND / RATE,
                (b - start) * SECOND / RATE,
            )?;
        }
    }
    writer.Finalize()?;
    drop(writer);
    let info = metadata(&open(file)?)?;
    if info["video_codec"] != job["codec"]
        || info["width"] != w
        || info["height"] != h
        || (sound && info["audio_codec"] != "aac")
        || (number(&info, "seconds") - count as f64 / fps as f64).abs()
            > 0.5 / fps as f64 + if sound { 0.05 } else { 0. }
    {
        return Err(err(format!("unexpected export metadata: {info}")));
    }
    Ok(info)
}
