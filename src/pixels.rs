//! Top-down BGRA to limited-range BT.709 NV12 for Media Foundation.
pub fn to_nv12(src: &[u8], w: usize, h: usize, dst: &mut [u8]) {
    let (luma, chroma) = dst.split_at_mut(w * h);
    for y in (0..h).step_by(2) {
        for x in (0..w).step_by(2) {
            let i = y * w + x;
            let (mut r, mut g, mut b) = (0, 0, 0);
            for j in [i, i + 1, i + w, i + w + 1] {
                let (bb, gg, rr) = (
                    src[4 * j] as i32,
                    src[4 * j + 1] as i32,
                    src[4 * j + 2] as i32,
                );
                luma[j] = (16 + ((47 * rr + 157 * gg + 16 * bb + 128) >> 8)).min(235) as u8;
                r += rr;
                g += gg;
                b += bb;
            }
            let k = y / 2 * w + x;
            chroma[k] = (128 + ((-26 * r - 86 * g + 112 * b + 512) >> 10)) as u8;
            chroma[k + 1] = (128 + ((112 * r - 102 * g - 10 * b + 512) >> 10)) as u8;
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn nv12_rows_and_chroma_order() {
        let mut dst = [0; 12];
        let red = [0, 0, 255, 255];
        let blue = [255, 0, 0, 255];
        let src = [red, red, blue, blue, red, red, blue, blue].concat();
        to_nv12(&src, 4, 2, &mut dst);
        assert_eq!(dst, [63, 63, 32, 32, 63, 63, 32, 32, 102, 240, 240, 118]);
        to_nv12(&[255; 32], 4, 2, &mut dst);
        assert_eq!(
            dst,
            [235, 235, 235, 235, 235, 235, 235, 235, 128, 128, 128, 128]
        );
    }
}
