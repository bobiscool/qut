//! Both decoders report one activity bit per 20 ms. All edit decisions live here.
use super::*;

struct Settings {
    db: i32,
    min_ms: u32,
    pad_ms: u32,
}

impl Settings {
    fn parse(mut args: &[String]) -> Res<Self> {
        let mut s = Self {
            db: -38,
            min_ms: 500,
            pad_ms: 120,
        };
        while let [flag, value, rest @ ..] = args {
            let err = || format!("invalid value for {flag}");
            match flag.as_str() {
                "--db" => s.db = value.parse().map_err(|_| err())?,
                "--min-ms" => s.min_ms = value.parse().map_err(|_| err())?,
                "--pad-ms" => s.pad_ms = value.parse().map_err(|_| err())?,
                _ => return Err(format!("unknown roughcut option: {flag}")),
            }
            args = rest;
        }
        check(args.is_empty(), "expected roughcut options with values")?;
        check(
            (-96..=0).contains(&s.db) && (20..=60_000).contains(&s.min_ms) && s.pad_ms <= 30_000,
            "expected --db -96..0, --min-ms 20..60000, --pad-ms 0..30000",
        )?;
        Ok(s)
    }

    fn ranges(&self, bits: &str, fps: u32, frames: u32) -> Res<Vec<(u32, u32)>> {
        check(
            bits.len() <= 60_000 && bits.bytes().all(|b| matches!(b, b'0' | b'1')),
            "invalid activity data",
        )?;
        check(
            bits.contains('1'),
            "no audio above threshold, lower --db or use init",
        )?;
