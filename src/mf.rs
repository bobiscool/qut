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
