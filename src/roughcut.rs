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
        let mut start = 0;
        let mut kept = Vec::new();
        let mut pos = 0;
        // Remove only entire frames inside a long quiet span. Round both cuts
        // towards the silence so neither neighbouring sound loses a sample.
        for quiet in bits.split('1') {
            let end = pos + quiet.len() as u32 * 20;
            let right = (end * fps).min(frames * 1000);
            if right.saturating_sub(pos * fps) >= self.min_ms * fps {
                let a = if pos == 0 {
                    0
                } else {
                    ((pos + self.pad_ms) * fps).div_ceil(1000)
                };
                let b = if right == frames * 1000 {
                    frames
                } else {
                    end.saturating_sub(self.pad_ms) * fps / 1000
                };
                if b > a {
                    if a > start {
                        kept.push((start, a));
                    }
                    start = b;
                }
            }
            pos = end + 20;
        }
        if start < frames {
            kept.push((start, frames));
        }
        check(!kept.is_empty(), "no active video frames, use init")?;
        check(
            kept.len() <= 200,
            "roughcut exceeds 200 clips, raise --min-ms",
        )?;
        Ok(kept)
    }
}

pub fn run(cwd: &Path, src: &str, args: &[String]) -> Res<Value> {
    let (out, opts) = match args {
        [file, rest @ ..] if !file.starts_with("--") => {
            let out = cwd.join(file);
            check(
                file.ends_with(".json") && !out.exists(),
                "expected a new .json path",
            )?;
            (Some(out), rest)
        }
        _ => (None, args),
    };
    let settings = Settings::parse(opts)?;
    let path = media(cwd, src)?;
    let info = engine::call(json!({"src":path,"power":10f64.powf(settings.db as f64 / 10.)}))?;
    let dir = out.as_deref().and_then(Path::parent).unwrap_or(cwd);
    let mut doc = source_project(&info, &path, dir)?;
    let frames = doc["clips"][0]["frames"].as_u64().unwrap() as u32;
    let fps = doc["fps"].as_u64().unwrap() as u32;
    let ranges = settings.ranges(
        info["activity"].as_str().ok_or("missing activity data")?,
        fps,
        frames,
    )?;
    let source = &doc["clips"][0]["src"];
    let mut spans = Vec::new();
    let mut clips = Vec::new();
    let mut at = 0;
    for (i, (start, end)) in ranges.into_iter().enumerate() {
        let id = format!("cut{:03}", i + 1);
        let n = end - start;
        clips.push(json!({"id":id,"src":source,"start":start,"frames":n}));
        spans.push(json!({"id":id,"start":start,"frames":n,"at":at}));
        at += n;
    }
    if let Some(file) = &out {
        doc["clips"] = Value::Array(clips);
        plan(doc.clone(), dir)?;
        create_file(
            file,
            &serde_json::to_vec_pretty(&doc).map_err(|e| e.to_string())?,
        )?;
    }
    Ok(
        json!({"project":out,"fps":fps,"source_frames":frames,"frames":at,"removed_frames":frames-at,
        "clips":spans,"db":settings.db,"min_ms":settings.min_ms,"pad_ms":settings.pad_ms}),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn defaults() -> Settings {
        Settings::parse(&[]).unwrap()
    }

    #[test]
    fn handles_head_tail_and_short_internal_pauses() {
        let bits = format!("{}1{}1{}", "0".repeat(25), "0".repeat(24), "0".repeat(25));
        assert_eq!(defaults().ranges(&bits, 50, 76).unwrap(), [(19, 57)]);
    }

    #[test]
    fn rounds_into_silence_and_preserves_padding() {
        let bits = format!("1{}1", "0".repeat(48));
        for fps in [24, 25, 30, 50, 60] {
            let s = defaults().ranges(&bits, fps, fps).unwrap();
            let edge = (140 * fps).div_ceil(1000);
            assert_eq!(s, [(0, edge), (fps - edge, fps)]);
        }
    }

    #[test]
    fn large_handles_do_not_create_overlaps() {
        let mut s = defaults();
        s.pad_ms = 500;
        assert_eq!(
            s.ranges(&format!("1{}1", "0".repeat(25)), 50, 27).unwrap(),
            [(0, 27)]
        );
    }

    #[test]
    fn no_partial_or_empty_edits() {
        let s = defaults();
        assert!(s.ranges("000", 30, 1).is_err());
        assert!(s.ranges("10x", 50, 3).is_err());
        assert!(s
            .ranges(&("1".to_owned() + &"0".repeat(25)).repeat(201), 50, 5226)
            .is_err());
        assert_eq!(
            s.ranges(&"1".repeat(60000), 60, 72000).unwrap(),
            [(0, 72000)]
        );
    }

    #[test]
    fn rejects_invalid_thresholds_and_incomplete_flags() {
        for flag in ["--db", "--min-ms", "--pad-ms", "--unknown"] {
            assert!(Settings::parse(&[flag.into(), "999999".into()]).is_err());
            assert!(Settings::parse(&[flag.into()]).is_err());
        }
    }
}
