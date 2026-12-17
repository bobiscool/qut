//! Optional, project-local Studio review log. No client-supplied paths.
use super::*;
use std::io::{self, Read, Write};

const MAX_BYTES: u64 = 8 * 1024 * 1024;
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Input {
    frame: u64,
    text: String,
    point: Option<Point>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Point {
    u: f64,
    v: f64,
}

fn record(data: &[u8], view: &Value) -> Option<Value> {
    let Input { frame, text, point } = serde_json::from_slice(data).ok()?;
    let text = text.trim();
    let plan = &view["plan"];
    if text.is_empty() || text.chars().count() > 1000 || frame >= plan["frames"].as_u64()? {
        return None;
    }
    let (clip, offset) = plan["clips"].as_array()?.iter().rev().find_map(|c| {
        let offset = frame.checked_sub(c["at"].as_u64()?)?;
        (offset < c["frames"].as_u64()?).then_some((&c["id"], offset))
    })?;
    let point = if let Some(Point { u, v }) = point {
        if ![u, v].iter().all(|a| (0.0..=1.0).contains(a)) {
            return None;
        }
        let (w, h) = (plan["width"].as_u64()?, plan["height"].as_u64()?);
        let pixel = |a: f64, n: u64| ((a * n as f64) as u64).min(n.saturating_sub(1));
        json!({"u":u,"v":v,"x":pixel(u,w),"y":pixel(v,h),"width":w,"height":h})
    } else {
        Value::Null
    };
    let stamp = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .ok()?
        .as_millis() as u64;
    Some(
        json!({"id":engine::nonce().ok()?,"stamp":stamp,"project":view["name"],"version":view["file"],
        "fps":plan["fps"],"frame":frame,"clip":clip,"offset":offset,"point":point,"text":text}),
    )
}

fn log(path: &Path, note: Option<&Value>) -> io::Result<Value> {
    let mut name = path.as_os_str().to_owned();
    name.push(".qut-notes.jsonl");
    let path = PathBuf::from(name);
    match fs::symlink_metadata(&path) {
        Ok(m) if !m.is_file() || m.len() > MAX_BYTES => {
            return Err(io::ErrorKind::InvalidData.into())
        }
        Err(e) if e.kind() == io::ErrorKind::NotFound && note.is_none() => return Ok(json!([])),
        Err(e) if e.kind() != io::ErrorKind::NotFound => return Err(e),
        _ => {}
    }
    if let Some(n) = note {
        let mut options = fs::OpenOptions::new();
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        let mut file = options.append(true).create(true).open(path)?;
        let line = format!("{n}\n");
        if file.metadata()?.len() + line.len() as u64 > MAX_BYTES {
            return Err(io::ErrorKind::InvalidData.into());
        }
        file.write_all(line.as_bytes())?;
        return Ok(n.clone());
    }
    let mut text = String::new();
    fs::File::open(path)?
        .take(MAX_BYTES)
        .read_to_string(&mut text)?;
    let mut rows = Vec::<Value>::new();
    let mut by_id = BTreeMap::<String, usize>::new();
    for v in text
        .lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
    {
        let Some(id) = v["id"].as_str() else { continue };
        if v["frame"].is_u64() && v["text"].is_string() {
            by_id.insert(id.to_owned(), rows.len());
            rows.push(v);
        } else if let (Some(&i), Some(done)) = (by_id.get(id), v["resolved"].as_bool()) {
            rows[i]["resolved"] = json!(done);
            rows[i]["resolution"] = v["resolution"].clone();
        }
    }
    Ok(Value::Array(rows))
}

pub(crate) fn command(path: &Path, args: &[String]) -> Res<Value> {
    let rows = log(path, None).map_err(|e| e.to_string())?;
    let (id, done, reason) = match args {
        [] => return Ok(rows),
        [a, id, reason]
            if a == "resolve" && !reason.trim().is_empty() && reason.chars().count() <= 1000 =>
        {
            (id, true, reason.trim())
        }
        [a, id] if a == "reopen" => (id, false, ""),
        _ => return Err("notes PROJECT [resolve ID MESSAGE | reopen ID]".into()),
    };
    let row = rows
        .as_array()
        .unwrap()
        .iter()
        .find(|n| n["id"].as_str() == Some(id))
        .ok_or("unknown note id")?;
    if row["resolved"].as_bool().unwrap_or(false) == done
        && row["resolution"].as_str().unwrap_or("") == reason
    {
        return Ok(row.clone());
    }
    let stamp = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .map_err(|e| e.to_string())?
        .as_millis() as u64;
    let change = json!({"id":id,"stamp":stamp,"resolved":done,"resolution":reason});
    log(path, Some(&change)).map_err(|e| e.to_string())?;
    let mut result = row.clone();
    result["resolved"] = json!(done);
    result["resolution"] = json!(reason);
    Ok(result)
}

pub(super) fn serve(
    s: &mut TcpStream,
    state: &Shared,
    file: &str,
    body: Option<&[u8]>,
    head: bool,
    extra: &str,
) -> io::Result<()> {
    let mut reply = |status: &str, data: Value| {
        let payload = data.to_string();
        write!(s,"HTTP/1.1 {status}\r\nContent-Type: application/json; charset=utf-8\r\n{extra}\r\nContent-Length: {}\r\n\r\n",payload.len())?;
        if !head {
            s.write_all(payload.as_bytes())?
        }
        Ok(())
    };
    let st = state.lock().unwrap();
    let Some(paths) = &st.notes else {
        return reply("404 Not Found", Value::Null);
    };
    let Some(view) = st.views.iter().find(|v| v["file"] == file) else {
        return reply("409 Conflict", Value::Null);
    };
    let Some(path) = file
        .split_once('-')
        .and_then(|(i, _)| i.parse::<usize>().ok())
        .and_then(|i| paths.get(i))
    else {
        return reply("404 Not Found", Value::Null);
    };
    let note = if let Some(bytes) = body {
        let Some(n) = record(bytes, view) else {
            return reply("400 Bad Request", Value::Null);
        };
        Some(n)
    } else {
        None
    };
    let result = log(path, note.as_ref());
    drop(st);
    match result {
        Ok(v) => reply(
            if body.is_some() {
                "201 Created"
            } else {
                "200 OK"
            },
            v,
        ),
        Err(_) => reply("500 Internal Server Error", Value::Null),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn validates_and_maps_points() {
        let view = json!({"file":"0-2.mp4","plan":{"width":848,"height":480,"fps":30,"frames":30,"clips":[{"id":"a","at":0,"frames":10},{"id":"b","at":10,"frames":20}]}});
        let make = |f: i64, u: f64| {
            record(
                json!({"frame":f,"text":"  hi\nthere ","point":{"u":u,"v":1.0}})
                    .to_string()
                    .as_bytes(),
                &view,
            )
        };
        let n = make(10, 0.5).unwrap();
        assert_eq!(n["clip"], "b");
        assert_eq!(n["offset"], 0);
        assert_eq!(n["point"]["x"], 424);
        assert_eq!(n["point"]["y"], 479);
        assert!(make(30, 0.1).is_none() && make(-1, 0.1).is_none() && make(2, 1.1).is_none());
        assert!(record(br#"{"frame":2,"text":" "}"#, &view).is_none());
        assert!(record(br#"{"frame":2,"text":"ok","path":"x"}"#, &view).is_none());
        let path = env::temp_dir().join(engine::nonce().unwrap());
        assert_eq!(log(&path, None).unwrap(), json!([]));
        log(&path, Some(&n)).unwrap();
        assert_eq!(log(&path, None).unwrap(), json!([n]));
        fs::remove_file(path.with_extension("qut-notes.jsonl")).unwrap();
    }
    #[test]
    fn resolves_only_the_requested_note_and_preserves_input() {
        let path = env::temp_dir().join(engine::nonce().unwrap());
        for id in ["a", "b"] {
            log(
                &path,
                Some(&json!({"id":id,"text":"hello","frame":7,"point":{"x":9}})),
            )
            .unwrap();
        }
        let resolve = |id: &str| command(&path, &["resolve".into(), id.into(), "verified".into()]);
        assert!(resolve("missing").is_err());
        resolve("b").unwrap();
        let file = path.with_extension("qut-notes.jsonl");
        let size = fs::metadata(&file).unwrap().len();
        resolve("b").unwrap();
        assert_eq!(size, fs::metadata(&file).unwrap().len());
        let rows = command(&path, &[]).unwrap();
        assert_eq!(rows.as_array().unwrap().len(), 2);
        assert!(rows[0]["resolved"].is_null());
        assert_eq!(rows[1]["resolved"], true);
        assert_eq!(rows[1]["resolution"], "verified");
        assert_eq!(rows[1]["point"]["x"], 9);
        command(&path, &["reopen".into(), "b".into()]).unwrap();
        assert_eq!(command(&path, &[]).unwrap()[1]["resolved"], false);
        fs::remove_file(file).unwrap();
    }
}
