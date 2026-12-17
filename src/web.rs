// Optional offline engine. Only the exact distribution payload is ever executed.
// The renderer receives opaque indices for the files referenced by this job.
use super::*;
use std::{
    collections::BTreeMap,
    io::{self, BufRead, BufReader, Read, Seek, SeekFrom, Write},
    net::{TcpListener, TcpStream},
    path::PathBuf,
    process::{Command, Stdio},
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc, Arc,
    },
    thread,
    time::{Duration, Instant},
};
const BUDGET: u64 = 4_000_000;
const PACK: &[u8] = include_bytes!("../web/render.deflate");
fn payload() -> Res<Vec<u8>> {
    miniz_oxide::inflate::decompress_to_vec_with_limit(PACK, BUDGET as usize)
        .map_err(|_| "damaged web package".into())
}
pub(crate) fn home() -> Res<PathBuf> {
    let root = env::var_os("QUT_HOME")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .or_else(|| {
            env::var_os(if cfg!(windows) {
                "LOCALAPPDATA"
            } else {
                "HOME"
            })
            .map(|h| PathBuf::from(h).join(".qut"))
        })
        .ok_or("set QUT_HOME")?;
    Ok(root)
}
fn location() -> Res<PathBuf> {
    Ok(home()?.join("addons").join("web.js"))
}
fn browser() -> Option<PathBuf> {
    if let Some(p) = env::var_os("QUT_BROWSER") {
        let p = PathBuf::from(p);
        return (p.is_absolute() && p.is_file()).then_some(p);
    }
    let mut dirs = Vec::<PathBuf>::new();
    if cfg!(target_os = "macos") {
        for b in ["Google Chrome", "Microsoft Edge", "Chromium"] {
            dirs.push(format!("/Applications/{b}.app/Contents/MacOS/{b}").into());
        }
    }
    if cfg!(windows) {
        for k in ["ProgramFiles(x86)", "ProgramFiles", "LOCALAPPDATA"] {
            if let Some(r) = env::var_os(k) {
                for name in [
                    "Microsoft/Edge/Application/msedge.exe",
                    "Google/Chrome/Application/chrome.exe",
                ] {
                    dirs.push(Path::new(&r).join(name));
                }
            }
        }
    }
    if let Some(paths) = env::var_os("PATH") {
        for d in env::split_paths(&paths).filter(|p| p.is_absolute()) {
            for name in [
                "google-chrome-stable",
                "google-chrome",
                "microsoft-edge",
                "chromium",
                "chromium-browser",
                "chrome.exe",
                "msedge.exe",
            ] {
                dirs.push(d.join(name));
            }
        }
    }
    dirs.into_iter().find(|p| p.is_file())
}
fn core_size() -> Res<u64> {
    env::current_exe()
        .and_then(fs::metadata)
        .map(|m| m.len())
        .map_err(|e| e.to_string())
}
fn installed(path: &Path, data: &[u8]) -> bool {
    fs::symlink_metadata(path).is_ok_and(|m| m.is_file() && m.len() == data.len() as u64)
        && fs::read(path).is_ok_and(|b| b == data)
}
pub fn status() -> Res<Value> {
    let data = payload()?;
    let p = location()?;
    let exe = core_size()?;
    let present = installed(&p, &data);
    let b = browser();
    let metadata = fs::symlink_metadata(&p);
    let conflict = metadata.is_ok() && !present;
    let active = metadata.map_or(0, |m| m.len());
    let total = exe + data.len() as u64;
    let action = if conflict {
        "Unrecognized web.js. Choose a clean QUT_HOME or preserve it before installing."
    } else if total >= BUDGET {
        "Use a smaller release binary"
    } else if !present {
        "qut add web"
    } else if b.is_none() {
        "Set QUT_BROWSER to the absolute path of an installed Chrome or Edge executable"
    } else {
        "qut doctor web"
    };
    Ok(json!({
        "platform":env::consts::OS, "arch":env::consts::ARCH,
        "version":env!("CARGO_PKG_VERSION"), "backend":engine::backend()?,
        "limit_exclusive":BUDGET, "binary_bytes":exe, "installed_bytes":exe.saturating_add(active),
        "web":{
            "installed":present, "conflict":conflict, "browser":b, "file":p,
            "addon_bytes":data.len(), "with_web_bytes":total, "next":action
        },
        "accounting":"binary incl. offline pack + installed addon; existing browser, OS, cache and user media excluded"
    }))
}
pub fn add() -> Res<Value> {
    let data = payload()?;
    let p = location()?;
    check(
        core_size()? + (data.len() as u64) < BUDGET,
        "4 MB budget exceeded",
    )?;
    if !installed(&p, &data) {
        fs::create_dir_all(p.parent().unwrap()).map_err(|e| e.to_string())?;
        check(
            !p.try_exists().map_err(|e| e.to_string())?,
            "conflicting web.js, move it aside before adding web",
        )?;
        let temp = p.with_extension(engine::nonce()?);
        let result = create_file(&temp, &data)
            .and_then(|_| fs::hard_link(&temp, &p).map_err(|e| e.to_string()));
        let _ = fs::remove_file(temp);
        result?;
    }
    status()
}
pub fn remove() -> Res<Value> {
    let p = location()?;
    if p.try_exists().map_err(|e| e.to_string())? {
        check(
            installed(&p, &payload()?),
            "refusing to remove an unrecognized file",
        )?;
        fs::remove_file(p).map_err(|e| e.to_string())?;
    }
    status()
}
struct Job {
    ready: AtomicBool,
    token: String,
    host: String,
    files: Vec<PathBuf>,
    script: Vec<u8>,
    request: Vec<u8>,
    output: Option<PathBuf>,
    done: mpsc::Sender<Res<Value>>,
}
fn index(req: &mut Value) -> Vec<PathBuf> {
    let mut files = Vec::new();
    let mut intern = |d: &mut Value| {
        for k in ["src", "audio", "video", "image"] {
            if let Some(s) = d[k].as_str() {
                let path = PathBuf::from(s);
                let i = files.iter().position(|p| *p == path).unwrap_or_else(|| {
                    files.push(path);
                    files.len() - 1
                });
                d[k] = json!(format!("asset/{i}"));
            }
        }
    };
    intern(req);
    if let Some(p) = req.get_mut("plan") {
        for kind in ["clips", "layers"] {
            for d in p[kind].as_array_mut().unwrap() {
                intern(d);
            }
        }
    }
    for k in ["out", "sheet"] {
        if req[k].is_string() {
            req[k] = json!(true);
        }
    }
    files
}
const EXTRA:&str="Connection: close\r\nCache-Control: no-store\r\nX-Content-Type-Options: nosniff\r\nReferrer-Policy: no-referrer\r\nCross-Origin-Resource-Policy: same-origin\r\nContent-Security-Policy: default-src 'none'; script-src 'self' 'wasm-unsafe-eval'; connect-src 'self'; img-src 'self' blob:; worker-src 'self' blob:";
fn reply(s: &mut TcpStream, mime: &str, b: &[u8]) -> io::Result<()> {
    write!(
        s,
        "HTTP/1.1 200 OK\r\n{EXTRA}\r\nContent-Type: {mime}\r\nContent-Length: {}\r\n\r\n",
        b.len()
    )?;
    s.write_all(b)
}
fn receive(mut s: TcpStream, j: &Job) -> io::Result<()> {
    // Darwin inherits O_NONBLOCK on accept. Individual file streams must use blocking I/O.
    s.set_nonblocking(false)?;
    s.set_read_timeout(Some(Duration::from_secs(30)))?;
    s.set_write_timeout(Some(Duration::from_secs(30)))?;
    let mut input = BufReader::new(s.try_clone()?);
    let mut head = String::new();
    let mut fields = BTreeMap::new();
    {
        let mut reader = (&mut input).take(16384);
        reader.read_line(&mut head)?;
        for l in reader.lines() {
            let l = l?;
            if l.is_empty() {
                break;
            }
            if let Some((k, v)) = l.split_once(':') {
                fields.insert(k.to_ascii_lowercase(), v.trim().to_owned());
            }
        }
    }
    let mut line = head.split_ascii_whitespace();
    let method = line.next().unwrap_or("");
    let Some(path) = line.next().and_then(|s| s.strip_prefix(&j.token)) else {
        return Ok(());
    };
    if env::var_os("QUT_WEB_DEBUG").is_some() {
        eprintln!("qut: {method} {path}");
    }
    if fields.get("host") != Some(&j.host) {
        return Ok(());
    }
    if method == "POST" && fields.get("origin") == Some(&format!("http://{}", j.host)) {
        let n = fields
            .get("content-length")
            .and_then(|v| v.parse::<u64>().ok())
            .unwrap_or(0);
        if path == "output" && n > 0 {
            if let Some(p) = &j.output {
                let mut f = fs::File::create_new(p)?;
                let wrote = io::copy(&mut input.take(n), &mut f);
                drop(f);
                if !matches!(wrote,Ok(k) if k==n) {
                    let _ = fs::remove_file(p);
                    return Err(io::Error::other("incomplete output"));
                }
                return reply(&mut s, "text/plain", b"ok");
            }
        } else if path == "done" && (1..65536).contains(&n) {
            let mut b = vec![0; n as usize];
            input.read_exact(&mut b)?;
            let obj: Value = serde_json::from_slice(&b)?;
            let result = if let Some(e) = obj["error"].as_str() {
                Err(e.to_owned())
            } else {
                Ok(obj)
            };
            let _ = reply(&mut s, "text/plain", b"done");
            let _ = j.done.send(result);
            return Ok(());
        }
    } else if method == "GET" || method == "HEAD" {
        match path{
            ""=>return reply(&mut s,"text/html",br#"<!doctype html><meta charset="utf-8"><title>Qut local render</title><script src="guard.js"></script><script src="worker.js"></script>"#),
            "guard.js"=>return reply(&mut s,"text/javascript",br#"function fail(message){console.error(String(message));fetch('done',{method:'POST',body:JSON.stringify({error:message})})}
onerror=message=>fail(String(message));onunhandledrejection=e=>fail(String(e.reason));"#),
            "worker.js"=>return reply(&mut s,"text/javascript",&j.script),
            "job"=>{j.ready.store(true, Ordering::Relaxed);return reply(&mut s,"application/json",&j.request)},
            _=>{}
        }
        if let Some(p) = path
            .strip_prefix("asset/")
            .and_then(|k| k.parse::<usize>().ok())
            .and_then(|k| j.files.get(k))
        {
            let mut f = fs::File::open(p)?;
            let total = f.metadata()?.len();
            let range = fields
                .get("range")
                .and_then(|s| s.strip_prefix("bytes="))
                .and_then(|s| s.split_once('-'));
            let (start, end) = match range {
                Some(("", r)) => (
                    total.saturating_sub(r.parse().unwrap_or(0)),
                    total.saturating_sub(1),
                ),
                Some((l, r)) => (
                    l.parse::<u64>().unwrap_or(0),
                    r.parse::<u64>()
                        .unwrap_or(total)
                        .min(total.saturating_sub(1)),
                ),
                None => (0, total.saturating_sub(1)),
            };
            if start > end || total == 0 {
                return write!(s,"HTTP/1.1 416 Range Not Satisfiable\r\nContent-Range: bytes */{total}\r\nConnection: close\r\n\r\n");
            }
            let status = if range.is_some() {
                format!("206 Partial Content\r\nContent-Range: bytes {start}-{end}/{total}")
            } else {
                "200 OK".into()
            };
            let len = end - start + 1;
            write!(s,"HTTP/1.1 {status}\r\n{EXTRA}\r\nContent-Type: application/octet-stream\r\nAccept-Ranges: bytes\r\nContent-Length: {len}\r\n\r\n")?;
            if method != "HEAD" {
                f.seek(SeekFrom::Start(start))?;
                io::copy(&mut f.take(len), &mut s)?;
            }
            return Ok(());
        }
    }
    s.write_all(b"HTTP/1.1 404 Not Found\r\nConnection: close\r\n\r\n")
}
pub fn call(mut req: Value) -> Res<Value> {
    let data = payload()?;
    check(
        installed(&location()?, &data),
        "web addon missing or altered; run qut add web",
    )?;
    check(
        core_size()? + (data.len() as u64) < BUDGET,
        "4 MB budget exceeded",
    )?;
    let exe = browser()
        .ok_or("web requires an existing Chrome or Edge; set QUT_BROWSER to its absolute path")?;
    let server = TcpListener::bind("127.0.0.1:0").map_err(|e| e.to_string())?;
    server.set_nonblocking(true).map_err(|e| e.to_string())?;
    let host = server.local_addr().map_err(|e| e.to_string())?.to_string();
    let token = format!("/{}/", engine::nonce()?);
    let profile = env::temp_dir().join(format!("qut-web-{}", engine::nonce()?));
    let output = req["out"]
        .as_str()
        .or(req["sheet"].as_str())
        .map(PathBuf::from);
    let limit = if req["out"].is_string() || req["power"].is_number() {
        3600
    } else {
        45
    };
    let sheet = req["sheet"].as_str().map(str::to_owned);
    let files = index(&mut req);
    let (done, rx) = mpsc::channel();
    let url = format!("http://{host}{token}");
    let job = Arc::new(Job {
        ready: AtomicBool::new(false),
        token,
        host,
        files,
        script: data,
        request: req.to_string().into_bytes(),
        output,
        done,
    });
    fs::create_dir(&profile).map_err(|e| e.to_string())?;
    let mut cmd = Command::new(exe);

    cmd.args([
        "--headless",
        "--no-first-run",
        "--no-default-browser-check",
        "--disable-sync",
        "--disable-extensions",
        "--disable-background-networking",
        "--disable-component-update",
        "--disable-dev-shm-usage",
        "--mute-audio",
        "--disable-background-timer-throttling",
        "--disable-renderer-backgrounding",
    ])
    .arg(format!("--user-data-dir={}", profile.display()))
    .arg(&url)
    .stdin(Stdio::null())
    .stdout(Stdio::null());
    if env::var_os("QUT_WEB_DEBUG").is_none() {
        cmd.stderr(Stdio::null());
    } else {
        cmd.arg("--enable-logging=stderr");
    }
    let result = (|| -> Res<Value> {
        let mut child = cmd.spawn().map_err(|e| e.to_string())?;
        let start = Instant::now();
        let r = loop {
            if let Ok(msg) = rx.try_recv() {
                break msg;
            }
            if let Ok(Some(code)) = child.try_wait() {
                break Err(format!(
                    "browser stopped ({code}); set QUT_WEB_DEBUG=1 for diagnostics"
                ));
            }
            if start.elapsed().as_secs()
                > if job.ready.load(Ordering::Relaxed) {
                    limit
                } else {
                    30
                }
            {
                break Err("web renderer timed out".into());
            }
            match server.accept() {
                Ok((s, _)) => {
                    let j = job.clone();
                    thread::spawn(move || {
                        let status = receive(s, &j);
                        if env::var_os("QUT_WEB_DEBUG").is_some() {
                            eprintln!("qut: response {status:?}");
                        }
                    });
                }
                Err(e) if e.kind() == io::ErrorKind::WouldBlock => {
                    thread::sleep(Duration::from_millis(4))
                }
                Err(e) => break Err(e.to_string()),
            }
        };
        let _ = child.kill();
        let _ = child.wait();
        r
    })();
    // Only this invocation's newly-created isolated browser profile is removed.
    let _ = fs::remove_dir_all(&profile);
    result.map(|mut v| {
        if let Some(path) = sheet {
            v["file"] = json!(path);
        }
        v
    })
}
