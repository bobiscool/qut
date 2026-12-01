//! Both decoders report one activity bit per 20 ms. All edit decisions live here.
use super::*;

struct Settings {
    db: i32,
    min_ms: u32,
    pad_ms: u32,
}

