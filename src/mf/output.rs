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
