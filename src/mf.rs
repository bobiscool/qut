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
