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
