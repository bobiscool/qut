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
fn color(d: &Value, key: &str, default: u32) -> u32 {
    let s = string(d, key);
    match u32::from_str_radix(s, 16) {
        Ok(v) if s.len() == 8 => v.rotate_right(8),
        Ok(v) => 0xff000000 | v,
        _ => default,
    }
}
fn rect(r: &Value, w: f32, h: f32) -> [f32; 4] {
    std::array::from_fn(|i| r[i].as_f64().unwrap_or(0.) as f32 * if i % 2 == 0 { w } else { h })
}
impl Bitmap {
    unsafe fn make(w: u32, h: u32, mut pixels: Vec<u8>, format: i32) -> Result<Self> {
        let mut raw = null_mut();
        check_status(GdipCreateBitmapFromScan0(
            w as i32,
            h as i32,
            (4 * w) as i32,
            format,
            Some(pixels.as_mut_ptr()),
            &mut raw,
        ))?;
        Ok(Self {
            image: Image(raw.cast()),
            w: w as f32,
            h: h as f32,
            pixels,
        })
    }
    pub unsafe fn blank(w: u32, h: u32) -> Result<Self> {
        Self::make(w, h, vec![0; w as usize * h as usize * 4], ARGB)
    }
    pub unsafe fn video(w: u32, h: u32, pixels: Vec<u8>, rotation: u32) -> Result<Self> {
        let mut bmp = Self::make(w, h, pixels, RGB)?;
        if rotation != 0 {
            check_status(GdipImageRotateFlip(
                bmp.image.0,
                RotateFlipType((rotation / 90) as i32),
            ))?;
            if matches!(rotation, 90 | 270) {
                std::mem::swap(&mut bmp.w, &mut bmp.h);
            }
        }
        Ok(bmp)
    }
    pub unsafe fn load(file: &str) -> Result<Self> {
        let image = alloc!(Image, GdipLoadImageFromFile, &path(file));
        let (mut w, mut h) = (0, 0);
        check_status(GdipGetImageWidth(image.0, &mut w))?;
        check_status(GdipGetImageHeight(image.0, &mut h))?;
        if w == 0 || h == 0 {
            return Err(err("empty image"));
        }
        Ok(Self {
            image,
            w: w as f32,
            h: h as f32,
            pixels: vec![],
        })
    }
    pub unsafe fn title(d: &Value, p: &Value) -> Result<Self> {
        let [_, _, w, h] = rect(&d["rect"], int(p, "width") as f32, int(p, "height") as f32);
        let bmp = Self::blank(w.ceil() as u32, h.ceil() as u32)?;
        let g = alloc!(Graphics, GdipGetImageGraphicsContext, bmp.image.0);
        check_status(GdipGraphicsClear(g.0, color(d, "background", 0)))?;
        let family = alloc!(Family, GdipGetGenericFontFamilySansSerif);
        let brush = alloc!(Brush, GdipCreateSolidFill, color(d, "color", 0xffffffff));
        let layout = alloc!(Format, GdipCreateStringFormat, StringFormatFlagsNoWrap.0, 0);
        check_status(GdipSetStringFormatAlign(layout.0, StringAlignmentCenter))?;
        check_status(GdipSetStringFormatLineAlign(
            layout.0,
            StringAlignmentCenter,
        ))?;
        let text = HSTRING::from(string(d, "text"));
        let area = RectF {
            Width: w,
            Height: h,
            ..Default::default()
        };
        let size = d["size"].as_u64().unwrap_or(36) as f32;
        let font = alloc!(
            Font,
            GdipCreateFont,
            family.0,
            size,
            FontStyleBold.0,
            UnitPixel
        );
        let mut bounds = RectF::default();
        check_status(GdipMeasureString(
            g.0,
            &text,
            -1,
            font.0,
            &RectF::default(),
            layout.0,
            &mut bounds,
            null_mut(),
            null_mut(),
        ))?;
        let size = size * (w / bounds.Width).min(h / bounds.Height).min(1.);
        let fit = alloc!(
            Font,
            GdipCreateFont,
            family.0,
            size,
            FontStyleBold.0,
            UnitPixel
        );
        check_status(GdipDrawString(
            g.0,
            &text,
            -1,
            fit.0,
            &area,
            layout.0,
            brush.0.cast(),
        ))?;
        Ok(bmp)
    }
    pub fn position(&self, d: &Value, src: &Self, u: f32) -> [f32; 4] {
        let point = |v: &Value| {
            if d["src"].is_string() {
                let scale = v[0].as_f64().unwrap() as f32 * (self.w / src.w).max(self.h / src.h);
                let (w, h) = (src.w * scale, src.h * scale);
                let x = (self.w * 0.5 - w * v[1].as_f64().unwrap() as f32)
                    .max(self.w - w)
                    .min(0.);
                let y = (self.h * 0.5 - h * v[2].as_f64().unwrap() as f32)
                    .max(self.h - h)
                    .min(0.);
                [x, y, w, h]
            } else {
                rect(v, self.w, self.h)
            }
        };
        let (a, b) = if d["src"].is_string() {
            (&d["from"], &d["to"])
        } else {
            (&d["rect"], &d["end_rect"])
        };
        let a = point(a);
        let b = if b.is_null() { a } else { point(b) };
        std::array::from_fn(|i| a[i] + (b[i] - a[i]) * u)
    }
    pub unsafe fn draw(
        &mut self,
        src: &Self,
        area: [f32; 4],
        alpha: f32,
        contain: bool,
        mirror: bool,
    ) -> Result<()> {
        if alpha <= 0. {
            return Ok(());
        }
        let [mut x, mut y, mut w, mut h] = area;
        if contain {
            let scale = (w / src.w).min(h / src.h);
            x += (w - src.w * scale) * 0.5;
            y += (h - src.h * scale) * 0.5;
            w = src.w * scale;
            h = src.h * scale;
        }
        let g = alloc!(Graphics, GdipGetImageGraphicsContext, self.image.0);
        let attr = alloc!(Attr, GdipCreateImageAttributes);
        check_status(GdipSetImageAttributesWrapMode(
            attr.0,
            WrapModeTileFlipXY,
            0,
            false,
        ))?;
        if mirror {
            check_status(GdipScaleWorldTransform(g.0, -1., 1., MatrixOrderAppend))?;
            check_status(GdipTranslateWorldTransform(
                g.0,
                self.w,
                0.,
                MatrixOrderAppend,
            ))?;
        }
        if alpha < 1. {
            let mut m = ColorMatrix::default();
            for i in 0..5 {
                m.m[i * 6] = 1.;
            }
            m.m[18] = alpha;
            check_status(GdipSetImageAttributesColorMatrix(
                attr.0,
                ColorAdjustTypeBitmap,
                true,
                &m,
                null(),
                ColorMatrixFlagsDefault,
            ))?;
        }
        check_status(GdipDrawImageRectRect(
            g.0,
            src.image.0,
            x,
            y,
            w,
            h,
            0.,
            0.,
            src.w,
            src.h,
            UnitPixel,
            attr.0,
            0,
            null_mut(),
        ))
    }
    pub unsafe fn jpg(&self, file: &str) -> Result<()> {
        let jpeg = GUID::from_u128(0x557cf401_1a04_11d3_9a73_0000f81ef32e);
        // Save into a private path. Publish only with a non-overwriting link.
        let dst = Path::new(file);
        let tmp = dst.with_extension(engine::nonce().map_err(err)?);
        let name = tmp.to_str().ok_or_else(|| err("invalid output path"))?;
        let result = check_status(GdipSaveImageToFile(
            self.image.0,
            &path(name),
            &jpeg,
            null(),
        ))
        .and_then(|_| fs::hard_link(&tmp, dst).map_err(|e| err(e.to_string())));
        let _ = fs::remove_file(tmp);
        result
    }
    pub fn pixels(&self) -> &[u8] {
        &self.pixels
    }
}
