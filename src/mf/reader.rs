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
