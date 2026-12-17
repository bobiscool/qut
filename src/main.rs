mod distill;
mod engine;
#[cfg(windows)]
mod mf;
#[cfg(any(windows, test))]
mod pixels;
mod roughcut;
mod studio;
mod web;
// Qut • timing is always in project frames. Source files are never edited.
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{env, fs, path::Path, process};
type Res<T> = Result<T, String>;
#[cfg(target_os = "macos")]
mod apple;
fn one() -> f64 {
    1.
}
fn center() -> [f64; 3] {
    [1., 0.5, 0.5]
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Clip {
    id: String,
    src: String,
    #[serde(default)]
    start: i32,
    frames: i32,
    take: Option<i32>,
    #[serde(default)]
    freeze: bool,
    #[serde(default)]
    mirror: bool,
    #[serde(default)]
    dissolve: i32,
    #[serde(default = "one")]
    gain: f64,
    #[serde(default = "center")]
    from: [f64; 3],
    to: Option<[f64; 3]>,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Layer {
    id: String,
    on: String,
    #[serde(default)]
    offset: i32,
    frames: i32,
    #[serde(default)]
    start: i32,
    #[serde(default)]
    fade: i32,
    #[serde(default = "one")]
    gain: f64,
    audio: Option<String>,
    video: Option<String>,
    image: Option<String>,
    end_rect: Option<[f64; 4]>,
    text: Option<String>,
    rect: Option<[f64; 4]>,
    size: Option<i32>,
    color: Option<String>,
    background: Option<String>,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Project {
    width: i32,
    height: i32,
    fps: i32,
    clips: Vec<Clip>,
    #[serde(default)]
    layers: Vec<Layer>,
}
fn check(ok: bool, problem: &str) -> Res<()> {
    if ok {
        Ok(())
    } else {
        Err(problem.into())
    }
}
fn media(dir: &Path, src: &str) -> Res<String> {
    let p = dir.join(src);
    check(p.is_file(), &format!("file not found: {}", p.display()))?;
    Ok(p.canonicalize()
        .map_err(|e| e.to_string())?
        .to_string_lossy()
        .into_owned())
}
fn compile(p: Project, dir: &Path) -> Res<Value> {
    let valid_dim = |v: i32| (64..=4096).contains(&v) && v % 2 == 0;
    check(
        valid_dim(p.width) && valid_dim(p.height) && (1..=60).contains(&p.fps),
        "expected even dimensions 64..4096 and fps 1..60",
    )?;
    check(
        !p.clips.is_empty() && p.clips.len() <= 200 && p.layers.len() <= 500,
        "expected 1..200 clips and up to 500 layers",
    )?;
    let mut names = std::collections::HashMap::new();
    let mut clips = vec![];
    let mut layers = vec![];
    let mut end = 0i32;
    let mut avail = 0;
    let limit = 60 * 60 * 24 * p.fps;
    let valid_range = |s: i32, n: i32| (0..limit).contains(&s) && (1..=limit).contains(&n);
    for c in &p.clips {
        let id = &c.id;
        check(
            !c.freeze || c.take.is_none(),
            "freeze is incompatible with take",
        )?;
        let take = if c.freeze {
            1
        } else {
            c.take.unwrap_or(c.frames)
        };
        check(
            valid_range(c.start, take)
                && valid_range(0, c.frames)
                && (0..=avail).contains(&c.dissolve)
                && c.dissolve < c.frames
                && (0.0..=1.0).contains(&c.gain),
            &format!("{id}: invalid duration, gain or transition overlap"),
        )?;
        check(
            c.freeze || (0.125..=8.).contains(&(take as f64 / c.frames as f64)),
            &format!("{id}: playback speed outside 0.125..8"),
        )?;
        let at = end - c.dissolve;
        check(
            !id.trim().is_empty() && names.insert(id, at).is_none(),
            &format!("{id}: duplicate or empty id"),
        )?;
        for [z, x, y] in [c.from, c.to.unwrap_or(c.from)] {
            check(
                (1.0..=16.).contains(&z) && (0.0..=1.0).contains(&x) && (0.0..=1.0).contains(&y),
                &format!("{id}: invalid crop [zoom,focusX,focusY]"),
            )?;
        }
        let mut v = json!(c);
        v["at"] = json!(at);
        v["src"] = json!(media(dir, &c.src)?);
        v["take"] = json!(take);
        if c.freeze {
            v["gain"] = json!(0.);
        }
        v["to"] = json!(c.to.unwrap_or(c.from));
        clips.push(v);
        end = at + c.frames;
        avail = c.frames - c.dissolve;
        check(end <= limit, "timeline exceeds 24h")?;
    }
    let mut ids = std::collections::HashSet::new();
    for l in &p.layers {
        let id = &l.id;
        check(
            !id.trim().is_empty() && !names.contains_key(id) && ids.insert(id),
            &format!("{id}: duplicate or empty id"),
        )?;
        let at = names
            .get(&l.on)
            .ok_or_else(|| format!("{id}: unknown anchor {}", l.on))?
            .checked_add(l.offset)
            .ok_or("offset overflow")?;
        check(
            valid_range(l.start, l.frames)
                && at >= 0
                && at <= end - l.frames
                && (0..=l.frames / 2).contains(&l.fade)
                && (0.0..=1.).contains(&l.gain),
            &format!("{id}: outside timeline or invalid fade/gain"),
        )?;
        check(
            l.image.is_some() as u8
                + l.audio.is_some() as u8
                + l.video.is_some() as u8
                + l.text.is_some() as u8
                == 1,
            &format!("{id}: expected exactly one audio, video, image or text"),
        )?;
        let mut v = json!(l);
        v["at"] = json!(at);
        if let Some(src) = &l.audio {
            v["audio"] = json!(media(dir, src)?);
        }
        if let Some(src) = &l.video {
            v["video"] = json!(media(dir, src)?);
        }
        if let Some(img) = &l.image {
            v["image"] = json!(media(dir, img)?);
        }
        check(
            l.audio.is_none() || (l.end_rect.is_none() && l.rect.is_none()),
            "audio has no rect",
        )?;
        if l.audio.is_none() {
            for rect in [l.rect, l.end_rect.or(l.rect)] {
                let [x, y, w, h] = rect.ok_or("visual layer needs rect [left,top,width,height]")?;
                check(
                    x >= 0.
                        && y >= 0.
                        && w * p.width as f64 >= 1.
                        && h * p.height as f64 >= 1.
                        && x + w <= 1.00000001
                        && y + h <= 1.00000001,
                    "rect must fit canvas",
                )?;
            }
        }
        if let Some(text) = &l.text {
            check(
                !text.trim().is_empty() && (6..=512).contains(&l.size.unwrap_or(36)),
                "invalid text or size",
            )?;
            for c in [&l.color, &l.background].into_iter().flatten() {
                check(
                    (c.len() == 6 || c.len() == 8) && c.bytes().all(|b| b.is_ascii_hexdigit()),
                    "use RRGGBB or RRGGBBAA",
                )?;
            }
        }
        layers.push(v);
    }
    Ok(
        json!({"width":p.width,"height":p.height,"fps":p.fps,"frames":end,"clips":clips,"layers":layers}),
    )
}
fn read(p: &Path) -> Res<Value> {
    serde_json::from_slice(&fs::read(p).map_err(|e| format!("{}: {e}", p.display()))?)
        .map_err(|e| e.to_string())
}
fn plan(doc: Value, dir: &Path) -> Res<Value> {
    let v = compile(serde_json::from_value(doc).map_err(|e| e.to_string())?, dir)?;
    engine::call(json!({"plan":v}))?;
    Ok(v)
}
fn prepare(doc: Value, dir: &Path) -> Res<Value> {
    let v = compile(serde_json::from_value(doc).map_err(|e| e.to_string())?, dir)?;
    engine::validate(&v)?;
    Ok(v)
}
fn create_file(path: &Path, bytes: &[u8]) -> Res<()> {
    use std::io::Write;
    let mut f = fs::File::create_new(path).map_err(|e| format!("{}: {e}", path.display()))?;
    f.write_all(bytes).map_err(|e| e.to_string())
}
fn export(v: &Value, out: &Path) -> Res<Value> {
    render_range(v, out, 0, v["frames"].as_u64().unwrap(), "h264")
}
fn render_range(v: &Value, out: &Path, start: u64, frames: u64, codec: &str) -> Res<Value> {
    check(
        out.extension().is_some_and(|s| s == "mp4") && !out.exists(),
        "expected a new .mp4 path",
    )?;
    let folder = out.parent().unwrap_or(Path::new("."));
    let tmp = folder.join(format!(
        ".fc-{}-{}.mp4",
        process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let result =
        engine::call(json!({"plan":v,"out":tmp,"codec":codec,"start":start,"length":frames}))
            .and_then(|report| {
                fs::hard_link(&tmp, out).map_err(|e| e.to_string())?;
                Ok(json!({"file":out,"start":start,"frames":frames,"fps":v["fps"],"result":report}))
            });
    let _ = fs::remove_file(tmp);
    result
}
fn output_codec(options: &[String]) -> Res<&'static str> {
    match options {
        [] => Ok("h264"),
        [flag, codec] if flag == "--codec" => match codec.as_str() {
            "h264" | "avc" => Ok("h264"),
            "hevc" | "h265" => Ok("hevc"),
            _ => Err("expected --codec h264 or --codec hevc".into()),
        },
        _ => Err("expected --codec h264 or --codec hevc".into()),
    }
}
fn render_options(options: &[String], total: u64) -> Res<(&'static str, u64, u64)> {
    let (mut codec, mut start, mut frames) = (None, None, None);
    for pair in options.chunks(2) {
        let [flag, value] = pair else {
            return Err("missing render option value".into());
        };
        match flag.as_str() {
            "--codec" if codec.is_none() => codec = Some(output_codec(pair)?),
            "--start" if start.is_none() => {
                start = Some(
                    value
                        .parse::<u64>()
                        .map_err(|_| "expected nonnegative --start")?,
                )
            }
            "--frames" if frames.is_none() => {
                frames = Some(
                    value
                        .parse::<u64>()
                        .map_err(|_| "expected positive --frames")?,
                )
            }
            _ => return Err(format!("unknown or repeated render option: {flag}")),
        }
    }
    let start = start.unwrap_or(0);
    check(start < total, "--start must be inside the project")?;
    let frames = frames.unwrap_or(total - start);
    check(
        frames > 0 && frames <= total - start,
        "render range outside project",
    )?;
    Ok((codec.unwrap_or("h264"), start, frames))
}

// Exercise the actual composition and encoder, never present metadata as proof of export.
fn test_project(file: &Path, codec: &str) -> Res<Value> {
    let v = plan(read(file)?, file.parent().ok_or("invalid project path")?)?;
    let count = v["frames"]
        .as_u64()
        .unwrap()
        .min(v["fps"].as_u64().unwrap());
    let tmp = env::temp_dir().join(format!("qut-check-{}.mp4", engine::nonce()?));
    let result = render_range(&v, &tmp, 0, count, codec)?;
    fs::remove_file(&tmp).map_err(|e| e.to_string())?;
    Ok(
        json!({"backend":engine::backend()?, "source_ranges_checked":true, "sample_start":0,
        "sample_frames":count, "project_frames":v["frames"], "sample_export":result["result"]}),
    )
}
// Only auto-select for diagnostics. A render must use the backend chosen by the caller.
fn diagnose(file: &Path, codec: &str) -> Res<Value> {
    let primary = test_project(file, codec);
    #[cfg(target_os = "macos")]
    if let Err(ref error) = primary {
        if env::var_os("QUT_BACKEND").is_none()
            && web::status()
                .is_ok_and(|v| v["web"]["installed"] == true && v["web"]["browser"].is_string())
        {
            let output = process::Command::new(env::current_exe().map_err(|e| e.to_string())?)
                .env("QUT_BACKEND", "web")
                .args(["doctor", "project"])
                .arg(file)
                .args(["--codec", codec])
                .output()
                .map_err(|e| e.to_string())?;
            let mut reply: Value =
                serde_json::from_slice(&output.stdout).map_err(|e| e.to_string())?;
            if output.status.success() && reply["ok"] == true {
                let mut report = reply["data"].take();
                report["apple_error"] = json!(error);
                report["render_env"] = json!({"QUT_BACKEND":"web"});
                return Ok(report);
            }
            return Err(format!(
                "apple: {error} / web: {}",
                reply["error"].as_str().unwrap_or("test failed")
            ));
        }
    }
    primary
}
fn source_project(info: &Value, path: &str, dir: &Path) -> Res<Value> {
    let (w, h) = (
        info["width"].as_u64().unwrap_or(0),
        info["height"].as_u64().unwrap_or(0),
    );
    check(w >= 64 && h >= 64, "expected a video source")?;
    let scale = (4096. / w.max(h) as f64).min(1.);
    let size = |n: u64| ((n as f64 * scale / 2.).round() as u64) * 2;
    let fps = info["source_fps"]
        .as_f64()
        .unwrap_or(30.)
        .round()
        .clamp(1., 60.) as u32;
    let frames = (info["seconds"].as_f64().ok_or("unknown duration")? * fps as f64 + 0.000001)
        .floor() as u64;

    let rel = Path::new(path)
        .strip_prefix(dir.canonicalize().unwrap_or_else(|_| dir.to_path_buf()))
        .unwrap_or(Path::new(path));
    #[cfg(windows)]
    let rel = rel.to_string_lossy().replace('\\', "/");
    check(frames > 0, "source shorter than one frame")?;
    Ok(
        json!({"width":size(w),"height":size(h),"fps":fps,"clips":[{"id":"main","src":rel,"frames":frames}],"layers":[]}),
    )
}
fn run(args: &[String]) -> Res<Value> {
    let cwd = env::current_dir().map_err(|e| e.to_string())?;
    let at = |s: &String| cwd.join(s);
    match args {
        [a, b, s, options @ ..] if a == "doctor" && b == "project" => {
            diagnose(&at(s), output_codec(options)?)
        }
        [a] if a == "doctor" => web::status(),
        [a, b] if a == "doctor" && b == "web" => web::call(json!({"doctor":true})),
        [a, b] if a == "add" && b == "web" => web::add(),
        [a, b] if a == "remove" && b == "web" => web::remove(),
        [a, s] if a == "compile" => {
            let file = at(s);
            let p = compile(
                serde_json::from_value(read(&file)?).map_err(|e| e.to_string())?,
                file.parent().ok_or("invalid path")?,
            )?;
            Ok(json!({"validation":"structure_and_paths_only","plan":p}))
        }
        [] => Ok(
            json!({"commands":["help","doctor","add web","doctor web","doctor project PROJECT [--codec h264|hevc]","remove web","compile PROJECT","init FILE NEW.json","roughcut FILE [NEW.json] [--db -38] [--min-ms 500] [--pad-ms 120]","preview PROJECT SHOT_ID NEW.mp4","studio A.json [B.json ...] [--no-open] [--notes]","techniques [find KEYWORD | save PROJECT ID | from LIBRARY [KEYWORD]]","distill PROJECT [--checks]","notes PROJECT [resolve ID MESSAGE | reopen ID]","sheet FILE NEW.jpg","probe FILE","plan PROJECT","render PROJECT OUT.mp4 [--codec h264|hevc] [--start FRAME] [--frames COUNT]","patch PROJECT EDIT.json NEW.json","review NEW_DIR A.json [B.json ...]"]}),
        ),
        [a] if a == "help" || a == "--help" => Ok(json!({"schema":include_str!("contract.txt")})),
        [a] if a == "--version" => {
            Ok(json!({"version":env!("CARGO_PKG_VERSION"),"license":env!("CARGO_PKG_LICENSE")}))
        }
        [a, s, opts @ ..] if a == "roughcut" => roughcut::run(&cwd, s, opts),
        [a, s, o] if a == "init" => {
            let out = at(o);
            let path = media(&cwd, s)?;
            let info = engine::call(json!({"src":path}))?;
            let dir = out.parent().ok_or("invalid project path")?;
            let doc = source_project(&info, &path, dir)?;
            let frames = &doc["clips"][0]["frames"];
            let fps = &doc["fps"];
            plan(doc.clone(), dir)?;
            create_file(
                &out,
                &serde_json::to_vec_pretty(&doc).map_err(|e| e.to_string())?,
            )?;
            Ok(json!({"project":out,"frames":frames,"fps":fps}))
        }
        [a, s, id, o] if a == "preview" => {
            let p = studio::draft(prepare(
                read(&at(s))?,
                at(s).parent().ok_or("invalid project")?,
            )?);
            let shot = p["clips"]
                .as_array()
                .unwrap()
                .iter()
                .find(|x| x["id"] == *id)
                .ok_or("unknown shot")?;
            let at = shot["at"].as_u64().unwrap();
            let padding = p["fps"].as_u64().unwrap() / 2;
            let start = at.saturating_sub(padding);
            let end = (at + shot["frames"].as_u64().unwrap() + padding)
                .min(p["frames"].as_u64().unwrap());
            render_range(&p, &cwd.join(o), start, end - start, "h264")
        }
        [a, s] if a == "probe" => engine::call(json!({"src":media(&cwd,s)?})),
        [a, s] if a == "plan" => plan(read(&at(s))?, at(s).parent().ok_or("invalid project")?),
        [a, s, o] if a == "sheet" => {
            check(
                o.ends_with(".jpg") && !at(o).exists(),
                "expected a new .jpg path",
            )?;
            engine::call(json!({"src":media(&cwd,s)?,"sheet":at(o)}))
        }
        [a, s, o, options @ ..] if a == "render" => {
            let v = prepare(read(&at(s))?, at(s).parent().ok_or("invalid project")?)?;
            let (codec, start, frames) = render_options(options, v["frames"].as_u64().unwrap())?;
            render_range(&v, &at(o), start, frames, codec)
        }
        [a, s, e, o] if a == "patch" => {
            let src = at(s);
            let out = at(o);
            check(
                out.parent() == src.parent() && src != out,
                "write a new file next to the project",
            )?;
            let mut doc = read(&src)?;
            let patch = read(&at(e))?;
            for (id, op) in patch.as_object().ok_or("expected {id:{field:value}}")? {
                let mut found = false;
                for field in ["clips", "layers"] {
                    for c in doc
                        .get_mut(field)
                        .and_then(Value::as_array_mut)
                        .into_iter()
                        .flatten()
                    {
                        if c["id"] == *id {
                            for (k, v) in op.as_object().ok_or("invalid update")? {
                                check(k != "id", "ids are immutable")?;
                                c[k] = v.clone();
                            }
                            found = true;
                        }
                    }
                }
                check(found, &format!("unknown id: {id}"))?;
            }
            let v = plan(doc.clone(), src.parent().unwrap())?;
            create_file(
                &out,
                &serde_json::to_vec_pretty(&doc).map_err(|e| e.to_string())?,
            )?;
            Ok(json!({"project":out,"frames":v["frames"]}))
        }
        [a, args @ ..] if a == "techniques" => distill::techniques(args),
        [a, s] if a == "distill" => distill::run(&at(s), false),
        [a, s, flag] if a == "distill" && flag == "--checks" => distill::run(&at(s), true),
        [a, s, args @ ..] if a == "notes" => studio::notes::command(&at(s), args),
        [a, files @ ..] if a == "studio" => studio::start(files),
        [a, d, files @ ..] if a == "review" && !files.is_empty() => {
            let dir = at(d);
            let mut versions = vec![];
            for s in files {
                let file = at(s);
                let v = prepare(read(&file)?, file.parent().ok_or("invalid path")?)?;
                versions.push(
                    json!({"name":file.file_stem().unwrap_or_default().to_string_lossy(),"plan":v}),
                );
            }
            fs::create_dir(&dir).map_err(|e| e.to_string())?;
            for (i, version) in versions.iter().enumerate() {
                export(&version["plan"], &dir.join(format!("{}.mp4", i + 1)))?;
            }
            // Do not embed local file names or paths to the source assets in review links.
            for ver in &mut versions {
                studio::clean(&mut ver["plan"]);
            }
            let data = json!(versions).to_string().replace('<', "\\u003c");
            create_file(&dir.join("index.html"), studio::html(&data).as_bytes())?;
            Ok(json!({"review":dir.join("index.html"),"versions":files.len()}))
        }
        _ => Err("invalid arguments, run qut help".into()),
    }
}
fn main() {
    let r = run(&env::args().skip(1).collect::<Vec<_>>());
    match r {
        Ok(v) => println!("{}", json!({"ok":true,"data":v})),
        Err(e) => {
            println!("{}", json!({"ok":false,"error":e}));
            process::exit(1)
        }
    }
}

#[cfg(test)]
mod render_option_tests {
    use super::*;
    fn parse(s: &str) -> Res<(&'static str, u64, u64)> {
        render_options(
            &s.split_whitespace().map(str::to_string).collect::<Vec<_>>(),
            100,
        )
    }
    #[test]
    fn range_and_codec_are_independent() {
        assert_eq!(parse("").unwrap(), ("h264", 0, 100));
        assert_eq!(parse("--start 99").unwrap(), ("h264", 99, 1));
        assert_eq!(parse("--frames 12").unwrap(), ("h264", 0, 12));
        assert_eq!(
            parse("--frames 70 --codec h265 --start 30").unwrap(),
            ("hevc", 30, 70)
        );
        assert_eq!(parse("--codec avc").unwrap(), ("h264", 0, 100));
    }
    #[test]
    fn rejects_invalid_and_ambiguous_ranges() {
        for args in [
            "--start 100",
            "--start -1",
            "--frames 0",
            "--start 98 --frames 3",
            "--frames 18446744073709551615 --start 5",
            "--start",
            "--frames 5 --frames 3",
            "--start 2 --start 3",
            "--codec h264 --codec hevc",
            "--fps 25",
            "--codec bad",
        ] {
            assert!(parse(args).is_err(), "{args}");
        }
    }
}
