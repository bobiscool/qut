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

macro_rules! resource {
    ($name:ident,$ty:ty,$free:ident) => {
        struct $name(*mut $ty);
        impl Drop for $name {
            fn drop(&mut self) {
                unsafe {
                    let _ = $free(self.0.cast());
                }
            }
        }
    };
}
resource!(Image, GpImage, GdipDisposeImage);
resource!(Graphics, GpGraphics, GdipDeleteGraphics);
resource!(Attr, GpImageAttributes, GdipDisposeImageAttributes);
resource!(Family, GpFontFamily, GdipDeleteFontFamily);
resource!(Font, GpFont, GdipDeleteFont);
resource!(Brush, GpSolidFill, GdipDeleteBrush);
resource!(Format, GpStringFormat, GdipDeleteStringFormat);
macro_rules! alloc {
    ($ty:ident,$func:ident $(,$arg:expr)*)=>{{
        let mut handle=null_mut();
        check_status($func($($arg,)* &mut handle))?;
        $ty(handle)
    }}
}
const ARGB: i32 = 0x26200a;
const RGB: i32 = 0x22009;
pub struct Bitmap {
    image: Image,
    w: f32,
    h: f32,
    // GDI+ borrows this allocation until the image handle has been released.
    pixels: Vec<u8>,
}
