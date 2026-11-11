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
