//! GDI+ draws into the same top-down BGRA storage that feeds the encoder.
use super::*;
use std::ptr::{null, null_mut};
use std::result::Result::Ok;
use windows::Win32::Graphics::GdiPlus::*;

fn check_status(status: Status) -> Result<()> {
    if status.0 == 0 {
        Ok(())
    } else {
        Err(err(format!("GDI+ status {}", status.0)))
    }
}
pub struct Session(usize);
impl Session {
    pub unsafe fn start() -> Result<Self> {
        let mut token = 0;
        let init = GdiplusStartupInput {
            GdiplusVersion: 1,
            SuppressExternalCodecs: true.into(),
            ..Default::default()
        };
        check_status(GdiplusStartup(&mut token, &init, null_mut()))?;
        Ok(Self(token))
    }
}
impl Drop for Session {
    fn drop(&mut self) {
        unsafe { GdiplusShutdown(self.0) }
    }
}

