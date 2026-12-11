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
