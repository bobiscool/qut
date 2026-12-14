//! Windows native engine. Keep the COM apartment and every reader local to a job.
use super::*;
use windows::{
    core::{Error, Interface, Result, GUID, HSTRING, PROPVARIANT},
    Win32::{Foundation::E_FAIL, Media::MediaFoundation::*, System::Com::*},
};
mod draw;
mod output;
mod reader;
use draw::Bitmap;
use reader::*;

const SECOND: i64 = 10_000_000;
const RATE: i64 = 48_000;
const VIDEO: u32 = MF_SOURCE_READER_FIRST_VIDEO_STREAM.0 as u32;
const AUDIO: u32 = MF_SOURCE_READER_FIRST_AUDIO_STREAM.0 as u32;
fn err(s: impl AsRef<str>) -> Error {
    Error::new(E_FAIL, s.as_ref())
}
fn int(d: &Value, key: &str) -> i64 {
    d[key].as_i64().unwrap_or(0)
}
fn number(d: &Value, key: &str) -> f64 {
    d[key].as_f64().unwrap_or(0.)
}
fn string<'a>(d: &'a Value, key: &str) -> &'a str {
    d[key].as_str().unwrap_or("")
}
fn path(s: &str) -> HSTRING {
    // std::fs::canonicalize returns extended-length names. MF expects a DOS path.
    if let Some(unc) = s.strip_prefix(r"\\?\UNC\") {
        return HSTRING::from(format!(r"\\{unc}"));
    }
    HSTRING::from(s.strip_prefix(r"\\?\").unwrap_or(s))
}
pub fn call(request: Value) -> Res<Value> {
    unsafe { run_job(&request) }.map_err(|e| {
        format!("Media Foundation: {e}. Check Windows media components or try QUT_BACKEND=web.")
    })
}
unsafe fn run_job(job: &Value) -> Result<Value> {
    CoInitializeEx(None, COINIT_MULTITHREADED).ok()?;
    let result = (|| {
        MFStartup(MF_VERSION, MFSTARTUP_FULL)?;
        let result = dispatch(job);
        let _ = MFShutdown();
        result
    })();
    CoUninitialize();
    result
}
unsafe fn dispatch(job: &Value) -> Result<Value> {
    let _graphics = draw::Session::start()?;
    if let Some(src) = job["src"].as_str() {
        let reader = open(src)?;
        let mut info = metadata(&reader)?;
        if let Some(power) = job["power"].as_f64() {
            let seconds = number(&info, "seconds");
            if info["video"] != true || info["audio"] != true || !(0. < seconds && seconds <= 1200.)
            {
                return Err(err("roughcut requires video with audio up to 20 minutes"));
            }
            let mut pcm = Audio::new(reader, 0)?;
            info["activity"] = json!(pcm.activity(seconds, power)?);
        } else if let Some(file) = job["sheet"].as_str() {
            let seconds = number(&info, "seconds");
            let mut sheet = Bitmap::blank(1200, 675)?;
            let mut times = vec![];
            for i in 0..9 {
                let t = (seconds * SECOND as f64 * (2 * i + 1) as f64 / 18.) as i64;
                let mut video = Video::new(open(src)?, t)?;
                let (picture, pts) = video.at(t)?;
                sheet.draw(
                    picture,
                    [(i % 3) as f32 * 400., (i / 3) as f32 * 225., 400., 225.],
                    1.,
                    true,
                    false,
                )?;
                times.push(pts as f64 / SECOND as f64);
            }
            sheet.jpg(file)?;
            return Ok(json!({"file":file,"seconds":times}));
        }
        return Ok(info);
    }
    let p = &job["plan"];
    let fps = int(p, "fps");
    let clips = p["clips"].as_array().ok_or_else(|| err("missing clips"))?;
    let layers = p["layers"]
        .as_array()
        .ok_or_else(|| err("missing layers"))?;
    let mut tracks = vec![];
    for d in clips
        .iter()
        .chain(layers.iter().filter(|d| d["video"].is_string()))
        .chain(layers.iter().filter(|d| !d["video"].is_string()))
    {
        let track = Track::new(d, p, fps).map_err(|e| err(format!("{}: {e}", string(d, "id"))))?;
        tracks.push(track);
    }
    if !job["out"].is_string() {
        return Ok(json!({"valid":true}));
    }
    for (prev, clip) in tracks.iter_mut().zip(clips.iter().skip(1)) {
        prev.fade_out = int(clip, "dissolve") as f64;
    }
    output::render(job, &mut tracks)
}

struct Track<'a> {
    d: &'a Value,
    src: &'a str,
    audio: bool,
    video: bool,
    at: i64,
    end: i64,
    speed: f64,
    source_start: f64,
    gain: f32,
    freeze: bool,
    fade_in: f64,
    fade_out: f64,
    picture: Option<Bitmap>,
    decoder: Option<Video>,
    sound: Option<Audio>,
}
impl<'a> Track<'a> {
    unsafe fn new(d: &'a Value, p: &Value, fps: i64) -> Result<Self> {
        let at = int(d, "at");
        let frames = int(d, "frames");
        let main = d["src"].is_string();
        let take = if main { int(d, "take") } else { frames };
        let fade = int(d, "fade") as f64;
        let mut item = Self {
            d,
            src: "",
            at,
            end: at + frames,
            speed: take as f64 / frames as f64,
            source_start: int(d, "start") as f64,
            gain: number(d, "gain") as f32,
            freeze: d["freeze"] == true,
            video: false,
            audio: false,
            fade_in: if main {
                int(d, "dissolve") as f64
            } else {
                fade
            },
            fade_out: fade,
            picture: None,
            decoder: None,
            sound: None,
        };
        if let Some(image) = d["image"].as_str() {
            item.picture = Some(Bitmap::load(image)?);
        } else if d["text"].is_string() {
            item.picture = Some(Bitmap::title(d, p)?);
        } else {
            let sound = d["audio"].is_string();
            item.src = string(
                d,
                if main {
                    "src"
                } else if sound {
                    "audio"
                } else {
                    "video"
                },
            );
            let info = metadata(&open(item.src)?)?;
            if info[if sound { "audio" } else { "video" }] != true {
                return Err(err("missing required media track"));
            }
            if (int(d, "start") + take) as f64 / fps as f64 > number(&info, "seconds") + 0.0001 {
                return Err(err("source range out of bounds"));
            }
            item.video = !sound;
            item.audio = (main || sound) && info["audio"] == true && number(d, "gain") > 0.;
        }
        Ok(item)
    }
    fn level(&self, f: f64) -> f64 {
        let a = if self.fade_in > 0. {
            (f - self.at as f64) / self.fade_in
        } else {
            1.
        };
        let b = if self.fade_out > 0. {
            (self.end as f64 - f) / self.fade_out
        } else {
            1.
        };
        a.min(b).clamp(0., 1.)
    }
    fn time(&self, f: f64, fps: i64) -> i64 {
        let offset = if self.freeze {
            0.
        } else {
            (f - self.at as f64) * self.speed
        };
        ((self.source_start + offset) * SECOND as f64 / fps as f64).round() as i64
    }
    unsafe fn paint(&mut self, canvas: &mut Bitmap, f: i64, fps: i64) -> Result<()> {
        let t = self.time(f as f64, fps);
        let u = (f - self.at) as f32 / (self.end - self.at) as f32;
        let alpha = if self.d["src"].is_string() {
            // The outgoing image stays opaque under the incoming dissolve.
            if self.fade_in > 0. {
                ((f - self.at) as f64 / self.fade_in).min(1.)
            } else {
                1.
            }
        } else {
            self.level(f as f64)
        };
        let picture = if self.video {
            if self.decoder.is_none() {
                self.decoder = Some(Video::new(open(self.src)?, t)?);
            }
            self.decoder.as_mut().unwrap().at(t)?.0
        } else if let Some(image) = &self.picture {
            image
        } else {
            return Ok(());
        };
        let inset = self.d["video"].is_string() || self.d["image"].is_string();
        let rect = canvas.position(self.d, picture, u);
        canvas.draw(picture, rect, alpha as f32, inset, self.d["mirror"] == true)
    }
    unsafe fn mix(&mut self, pcm: &mut [[f32; 2]], first: i64, fps: i64) -> Result<()> {
        if !self.audio {
            return Ok(());
        }
        let origin = self
            .time(first as f64 * fps as f64 / RATE as f64, fps)
            .max(0);
        if self.sound.is_none() {
            self.sound = Some(Audio::new(open(self.src)?, origin)?);
        }
        for (j, pair) in pcm.iter_mut().enumerate() {
            let f = ((first + j as i64) * fps) as f64 / RATE as f64;
            let gain = self.gain * self.level(f) as f32;
            let time = self.time(f, fps);
            let samples = self.sound.as_mut().unwrap().at(time)?;
            for k in 0..2 {
                pair[k] += samples[k] * gain;
            }
        }
        Ok(())
    }
}
