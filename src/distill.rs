//! The editing agent interprets dialogue. Qut validates its decisions and
//! joins them to the local review log without reading a chat database.
use super::*;
use std::collections::{HashMap, HashSet};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Book {
    version: u32,
    decisions: Vec<Decision>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Decision {
    id: String,
    scope: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    name: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    tags: Vec<String>,
    evidence: String,
    when: String,
    action: String,
    verify: String,
    #[serde(default)]
    notes: Vec<String>,
    #[serde(default)]
    supersedes: Vec<String>,
}

fn summarize(book: Book, notes: &[Value], checks_only: bool) -> Res<Value> {
    check(book.version == 1, "unsupported decision version")?;
    let known: HashSet<_> = notes.iter().filter_map(|n| n["id"].as_str()).collect();
    let mut active = HashMap::new();
    let mut retired = Vec::new();
    let mut checks = Vec::new();
    let mut local = Vec::new();
    let mut techniques = Vec::new();
    let mut candidates = Vec::new();
    for d in &book.decisions {
        check(
            ["check", "project", "candidate", "technique"].contains(&d.scope.as_str()),
            &format!("{}: invalid decision scope", d.id),
        )?;
        check(
            [&d.id, &d.when, &d.action, &d.verify, &d.evidence]
                .iter()
                .all(|v| !v.trim().is_empty()),
            "empty decision field",
        )?;
        check(
            !active.contains_key(&d.id),
            &format!("duplicate decision: {}", d.id),
        )?;
        if d.scope == "technique" {
            check(
                valid_id(&d.id) && !d.name.trim().is_empty(),
                "techniques require a safe ID and a name",
            )?;
        }
        for id in &d.notes {
            check(
                known.contains(id.as_str()),
                &format!("{}: unknown note {id}", d.id),
            )?;
        }
        for id in &d.supersedes {
            // A tentative suggestion cannot silently retire a confirmed constraint.
            check(
                d.scope != "candidate" && active.get(id) == Some(&true),
                &format!("{}: cannot supersede {id}", d.id),
            )?;
            active.insert(id.clone(), false);
            retired.push(id);
        }
        active.insert(d.id.clone(), true);
    }
    for d in book.decisions.iter().filter(|d| active[&d.id]) {
        match d.scope.as_str() {
            "check" if checks_only => {
                checks.push(json!({"when":d.when,"action":d.action,"verify":d.verify}))
            }
            "check" => checks.push(json!(d)),
            "project" => local.push(d),
            "technique" => techniques.push(d),
            _ => candidates.push(d),
        }
    }
    if checks_only {
        return Ok(json!({"version":1,"checks":checks}));
    }
    Ok(
        json!({"version":1,"project":local,"checks":checks,"techniques":techniques,"candidates":candidates,"retired":retired}),
    )
}

// Report the current shot by ID and offset. A matching frame number alone
// cannot establish that an old comment describes the current picture.
fn anchor(n: &Value, plan: &Value) -> Option<Value> {
    let c = plan["clips"]
        .as_array()?
        .iter()
        .find(|c| c["id"] == n["clip"])?;
    let at = c["at"].as_u64()?;
    let len = c["frames"].as_u64()?;
    let offset = n["offset"].as_u64()?;
    if n["fps"] != plan["fps"] || offset >= len {
        return None;
    }
    let frame = at + offset;
    let rate = if c["freeze"] == true {
        0.0
    } else {
        c["take"].as_f64()? / len as f64
    };
    let layers: Vec<_> = plan["layers"]
        .as_array()?
        .iter()
        .filter(|l| {
            let start = l["at"].as_u64().unwrap_or(0);
            l["audio"].is_string()
                && start <= frame
                && frame < start + l["frames"].as_u64().unwrap_or(0)
        })
        .map(|l| &l["id"])
        .collect();
    Some(
        json!({"frame":frame,"moved":n["frame"]!=frame,"range":[at,at+len],"speed":rate,
               "clip_gain":c["gain"],"audio_layers":layers}),
    )
}

pub fn run(file: &Path, checks_only: bool) -> Res<Value> {
    let mut filename = file.as_os_str().to_owned();
    filename.push(".qut-decisions.json");
    let path = Path::new(&filename);
    let book = if path.try_exists().map_err(|e| e.to_string())? {
        serde_json::from_value(read(path)?).map_err(|e| format!("decisions: {e}"))?
    } else {
        check(!checks_only, "no decision file for this project")?;
        Book {
            version: 1,
            decisions: vec![],
        }
    };
    let mut rows = studio::notes::command(file, &[])?;
    let notes = rows.as_array_mut().ok_or("invalid notes")?;
    let mut out = summarize(book, notes, checks_only)?;
    if checks_only {
        check(file.is_file(), "project missing")?;
        return Ok(out);
    }
    let plan = compile(
        serde_json::from_value(read(file)?).map_err(|e| e.to_string())?,
        file.parent().ok_or("invalid project path")?,
    )?;
    for n in notes.iter_mut() {
        n["current"] = anchor(n, &plan).unwrap_or(Value::Null);
    }
    out["review"] = json!({"fps":plan["fps"],"frames":plan["frames"],
        "open":notes.iter().filter(|n|n["resolved"]!=true).count(),"notes":notes});
    Ok(out)
}

// Only explicit technique selections cross the project boundary. Keep note
// IDs, source descriptions, footage and the conversation out of the library.
#[derive(Serialize, Deserialize, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
struct Technique {
    id: String,
    name: String,
    tags: Vec<String>,
    when: String,
    action: String,
    verify: String,
}
fn valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 80
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}
fn store(dir: &Path, t: &Technique) -> Res<Value> {
    check(
        valid_id(&t.id),
        "use a short ASCII technique ID with letters, numbers, - or _",
    )?;
    fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let path = dir.join(format!("tech-{}.json", t.id));
    let v = json!(t);
    if path.try_exists().map_err(|e| e.to_string())? {
        check(
            read(&path)? == v,
            "technique ID already in use with different content; choose a new ID",
        )?;
    } else {
        create_file(
            &path,
            &serde_json::to_vec_pretty(t).map_err(|e| e.to_string())?,
        )?;
    }
    Ok(v)
}
fn find(dir: &Path, term: &str) -> Res<Value> {
    let query = term.to_lowercase();
    let mut found = Vec::<Technique>::new();
    if dir.try_exists().map_err(|e| e.to_string())? {
        for entry in fs::read_dir(dir).map_err(|e| e.to_string())? {
            let entry = entry.map_err(|e| e.to_string())?;
            let filename = entry.file_name();
            let name = filename.to_string_lossy();
            if !entry.file_type().map_err(|e| e.to_string())?.is_file()
                || !name.starts_with("tech-")
                || !name.ends_with(".json")
            {
                continue;
            }
            let t: Technique =
                serde_json::from_value(read(&entry.path())?).map_err(|e| format!("{name}: {e}"))?;
            if [&t.id, &t.name, &t.when, &t.action, &t.verify]
                .into_iter()
                .chain(&t.tags)
                .any(|s| s.to_lowercase().contains(&query))
            {
                found.push(t)
            }
        }
    }
    found.sort_by(|a, b| a.id.cmp(&b.id));
    Ok(json!(found))
}
pub fn techniques(args: &[String]) -> Res<Value> {
    if let [a, root, words @ ..] = args {
        if a == "from" && words.len() <= 1 {
            let dir = Path::new(root).join("techniques");
            check(dir.is_dir(), "missing techniques directory in library")?;
            return find(&dir, words.first().map(String::as_str).unwrap_or(""));
        }
    }
    let dir = web::home()?.join("techniques");
    match args {
        [] => find(&dir, ""),
        [a, s] if a == "find" => find(&dir, s),
        [a, s, id] if a == "save" => {
            let data = run(Path::new(s), false)?;
            let entry = data["techniques"]
                .as_array()
                .unwrap()
                .iter()
                .find(|v| v["id"].as_str() == Some(id))
                .ok_or("unknown or retired technique ID")?;
            let d: Decision = serde_json::from_value(entry.clone()).map_err(|e| e.to_string())?;
            store(
                &dir,
                &Technique {
                    id: d.id,
                    name: d.name,
                    tags: d.tags,
                    when: d.when,
                    action: d.action,
                    verify: d.verify,
                },
            )
        }
        _ => Err("techniques [find KEYWORD | save PROJECT ID | from LIBRARY [KEYWORD]]".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn entry(id: &str, scope: &str) -> Value {
        json!({"id":id,"scope":scope,"when":"cut","action":"listen","verify":"check sync","evidence":"private observation"})
    }
    fn report(rows: Vec<Value>, portable: bool) -> Res<Value> {
        let book = serde_json::from_value(json!({"version":1,"decisions":rows})).unwrap();
        summarize(book, &[json!({"id":"n1","text":"private note"})], portable)
    }

    #[test]
    fn checks_exclude_local_history_and_tentative_rules() {
        let mut new = entry("c", "check");
        new["supersedes"] = json!(["a"]);
        new["notes"] = json!(["n1"]);
        let data = report(
            vec![
                entry("a", "check"),
                entry("b", "project"),
                new,
                entry("d", "candidate"),
            ],
            true,
        )
        .unwrap();
        assert_eq!(
            data,
            json!({"version":1,"checks":[{"when":"cut","action":"listen","verify":"check sync"}]})
        );
    }
    #[test]
    fn references_must_be_real_and_unambiguous() {
        let mut d = entry("a", "project");
        assert!(report(vec![d.clone(), d.clone()], false).is_err());
        d["notes"] = json!(["missing"]);
        assert!(report(vec![d], false).is_err());
        let mut b = entry("b", "candidate");
        b["supersedes"] = json!(["a"]);
        assert!(report(vec![entry("a", "project"), b], false).is_err());
    }
    #[test]
    fn recut_uses_clip_offsets_and_rejects_missing_frames() {
        let p = json!({"fps":30,"clips":[{"id":"a","at":25,"frames":10,"take":5}],
            "layers":[{"id":"bed","at":20,"frames":10,"audio":"a.wav"}]});
        let mut n = json!({"fps":30,"frame":5,"clip":"a","offset":3});
        let a = anchor(&n, &p).unwrap();
        assert_eq!(a["frame"], 28);
        assert_eq!(a["moved"], true);
        assert_eq!(a["speed"], 0.5);
        assert_eq!(a["audio_layers"], json!(["bed"]));
        n["offset"] = json!(10);
        assert!(anchor(&n, &p).is_none());
        n["offset"] = json!(0);
        n["fps"] = json!(24);
        assert!(anchor(&n, &p).is_none());
    }

    #[test]
    fn techniques_are_searchable_idempotent_and_scoped() {
        let dir = env::temp_dir().join(engine::nonce().unwrap());
        let mut t = Technique {
            id: "turn".into(),
            name: "转身".into(),
            tags: vec!["Match Cut".into()],
            when: "when turning".into(),
            action: "cut".into(),
            verify: "watch".into(),
        };
        store(&dir, &t).unwrap();
        store(&dir, &t).unwrap();
        assert_eq!(find(&dir, "match").unwrap(), json!([t]));
        assert_eq!(find(&dir, "转身").unwrap(), json!([t]));
        t.action = "changed".into();
        assert!(store(&dir, &t).is_err());
        t.id = "../escape".into();
        assert!(store(&dir, &t).is_err());
        fs::remove_dir_all(dir).unwrap();
    }
}
