// One-way localhost preview. No shell, write APIs, directory serving, uploads or account.
use super::*;
use std::io::{BufRead, BufReader, Read, Seek, SeekFrom, Write};
use std::path::PathBuf;
use std::{
    collections::BTreeMap,
    net::{TcpListener, TcpStream},
    sync::{Arc, Mutex},
    thread,
    time::{Duration, SystemTime},
};
pub fn html(versions: &str) -> String {
    const UI: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/studio.deflate"));
    let src = miniz_oxide::inflate::decompress_to_vec(UI).expect("embedded studio");
    String::from_utf8(src)
        .expect("studio UTF-8")
        .replace("__VERSIONS__", versions)
}

#[derive(Default)]
struct State {
    files: BTreeMap<String, PathBuf>,
    views: Vec<Value>,
    message: String,
    revision: u64,
}
type Shared = Arc<Mutex<State>>;
fn respond(mut s: TcpStream, state: &Shared, root: &str) -> std::io::Result<()> {
    s.set_read_timeout(Some(Duration::from_secs(3)))?;
    s.set_write_timeout(Some(Duration::from_secs(8)))?;
    let mut req = BufReader::new((&s).take(16384));
    let mut line = String::new();
    req.read_line(&mut line)?;
    let mut header = line.split_whitespace();
    let head = match header.next() {
        Some("GET") => false,
        Some("HEAD") => true,
        _ => return Ok(()),
    };
    let Some(path) = header.next().and_then(|p| p.strip_prefix(root)) else {
        return s.write_all(b"HTTP/1.1 404 Not Found\r\nConnection: close\r\n\r\n");
    };
    let mut range = None;
    for l in req.lines() {
        let h = l?;
        if h.is_empty() {
            break;
        }
        if let Some(spec) = h.to_ascii_lowercase().strip_prefix("range: bytes=") {
            if let Some((lo, hi)) = spec.split_once('-') {
                if let Ok(start) = lo.parse::<u64>() {
                    range = Some((start, hi.parse::<u64>().ok()));
                }
            }
        }
    }
    let extra="Cache-Control: no-store\r\nReferrer-Policy: no-referrer\r\nCross-Origin-Resource-Policy: same-origin\r\nX-Content-Type-Options: nosniff\r\nConnection: close";
    if path.is_empty() || path == "state" {
        let (mime, body) = if path.is_empty() {
            (
                "text/html",
                include_str!("review.html").replace("__VERSIONS__", "null"),
            )
        } else {
            let st = state.lock().unwrap();
            (
                "application/json",
                json!({"revision":st.revision,"message":st.message,"versions":st.views})
                    .to_string(),
            )
        };
        write!(s,"HTTP/1.1 200 OK\r\nContent-Type: {mime}; charset=utf-8\r\n{extra}\r\nContent-Length: {}\r\n\r\n",body.len())?;
        if !head {
            s.write_all(body.as_bytes())?;
        }
    } else {
        let file = state
            .lock()
            .unwrap()
            .files
            .get(path)
            .and_then(|f| fs::File::open(f).ok());
        let Some(mut f) = file else {
            return s.write_all(b"HTTP/1.1 404 Not Found\r\nConnection: close\r\n\r\n");
        };
        let total = f.metadata()?.len();
        let (start, hi) = range.unwrap_or((0, None));
        let end = hi.unwrap_or(total - 1).min(total - 1);
        if start > end {
            return write!(
                s,
                "HTTP/1.1 416 Range Not Satisfiable\r\nContent-Range: bytes */{total}\r\n\r\n"
            );
        }
        let status = if range.is_some() {
            format!("206 Partial Content\r\nContent-Range: bytes {start}-{end}/{total}")
        } else {
            "200 OK".to_owned()
        };
        let n = end - start + 1;
        write!(s,"HTTP/1.1 {status}\r\nContent-Type: video/mp4\r\nAccept-Ranges: bytes\r\n{extra}\r\nContent-Length: {n}\r\n\r\n")?;
        if !head {
            f.seek(SeekFrom::Start(start))?;
            std::io::copy(&mut f.take(n), &mut s)?;
        }
    }
    Ok(())
}
pub fn clean(v: &mut Value) {
    for kind in ["clips", "layers"] {
        for c in v[kind].as_array_mut().unwrap() {
            for k in ["src", "audio", "video", "image"] {
                if c[k].is_string() {
                    c[k] = json!(true);
                }
            }
        }
    }
}
pub fn draft(mut v: Value) -> Value {
    let w = v["width"].as_f64().unwrap();
    let h = v["height"].as_f64().unwrap();
    let scale = (1280. / w.max(h)).min(1.);
    if scale < 1. && w.min(h) * scale >= 64. {
        for (key, d) in [("width", w), ("height", h)] {
            v[key] = json!((d * scale / 2.).round() as u32 * 2);
        }
        for l in v["layers"].as_array_mut().unwrap() {
            if l["text"].is_string() {
                l["size"] =
                    json!((l["size"].as_f64().unwrap_or(36.) * scale).round().max(1.) as u32);
            }
        }
    }
    v
}
fn stamp(paths: &[PathBuf]) -> Vec<Option<(SystemTime, u64)>> {
    paths
        .iter()
        .map(|p| {
            let m = fs::metadata(p).ok()?;
            Some((m.modified().ok()?, m.len()))
        })
        .collect()
}
pub fn start(args: &[String]) -> Res<Value> {
    let cwd = env::current_dir().map_err(|e| e.to_string())?;
    let files: Vec<_> = args
        .iter()
        .filter(|s| *s != "--no-open")
        .map(|s| cwd.join(s))
        .collect();
    check(
        !files.is_empty() && files.len() <= 8,
        "studio expects 1..8 projects",
    )?;
    let key = engine::nonce()?;
    let root = format!("/{key}/");
    let dir = env::temp_dir().join(format!("qut-{key}"));
    fs::create_dir(&dir).map_err(|e| e.to_string())?;
    let server = TcpListener::bind(("127.0.0.1", 0)).map_err(|e| e.to_string())?;
    let url = format!(
        "http://{}{root}",
        server.local_addr().map_err(|e| e.to_string())?
    );
    let state = Arc::new(Mutex::new(State {
        message: "准备预览".into(),
        ..State::default()
    }));
    let st = state.clone();
    thread::spawn(move || {
        for stream in server.incoming().flatten() {
            let st = st.clone();
            let root = root.clone();
            thread::spawn(move || {
                let _ = respond(stream, &st, &root);
            });
        }
    });
    println!("{}", json!({"ok":true,"url":url}));
    std::io::stdout().flush().ok();
    if !args.iter().any(|s| s == "--no-open") {
        engine::open_url(&url);
    }
    let mut watches: Vec<_> = files.iter().map(|f| vec![f.clone()]).collect();
    let mut last = vec![Vec::new(); files.len()];
    let mut views = vec![Value::Null; files.len()];
    let mut errors = vec![String::new(); files.len()];
    let mut generation = 0u64;
    loop {
        for (i, file) in files.iter().enumerate() {
            let current = stamp(&watches[i]);
            if current == last[i] {
                continue;
            }
            thread::sleep(Duration::from_millis(140));
            if stamp(&watches[i]) != current {
                continue;
            }
            last[i] = current;
            let name = file
                .file_stem()
                .unwrap_or_default()
                .to_string_lossy()
                .to_string();
            state.lock().unwrap().message = format!("编译中 · {name}");
            generation += 1;
            let id = format!("{i}-{generation}.mp4");
            let output = dir.join(&id);
            let result = (|| -> Res<Value> {
                let mut v = draft(prepare(read(file)?, file.parent().ok_or("invalid path")?)?);
                watches[i] = vec![file.clone()];
                for kind in ["clips", "layers"] {
                    for item in v[kind].as_array().unwrap() {
                        for k in ["src", "audio", "video", "image"] {
                            if let Some(path) = item[k].as_str() {
                                watches[i].push(PathBuf::from(path));
                            }
                        }
                    }
                }
                watches[i].sort();
                watches[i].dedup();
                last[i] = stamp(&watches[i]);
                export(&v, &output)?;
                if stamp(&watches[i]) != last[i] {
                    let _ = fs::remove_file(&output);
                    return Err("素材已变更，重新编译中".into());
                }
                clean(&mut v);
                Ok(json!({"name":name,"file":id,"plan":v}))
            })();
            let mut s = state.lock().unwrap();
            match result {
                Ok(view) => {
                    if let Some(old) = views[i]["file"].as_str() {
                        if let Some(f) = s.files.remove(old) {
                            let _ = fs::remove_file(f);
                        }
                    }
                    views[i] = view;
                    s.files.insert(id, output);
                    errors[i].clear();
                    s.revision += 1;
                    s.views = views.iter().filter(|v| !v.is_null()).cloned().collect();
                }
                Err(e) => errors[i] = format!("{name} · {e}"),
            }
            s.message = errors
                .iter()
                .filter(|e| !e.is_empty())
                .cloned()
                .collect::<Vec<_>>()
                .join(" / ");
            eprintln!(
                "{}",
                json!({"revision":s.revision,"error":s.message,"project":name})
            );
        }
        thread::sleep(Duration::from_millis(320));
    }
}
