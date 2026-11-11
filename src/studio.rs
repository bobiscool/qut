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
