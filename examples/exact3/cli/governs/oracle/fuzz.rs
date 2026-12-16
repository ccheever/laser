use exact_governs::checks::Workspace;
use exact_governs::cite;
use exact_governs::copied::Copy as GvCopy;
use exact_governs::discover;
use exact_governs::record::{self, Pattern, Record};
use exact_governs::tree;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::Instant;

// The unmodified discover.rs and tree.rs, each followed by one accessor that
// exposes a private item (`lex`, `Ignore::skips`). fuzz.py writes them and
// checks that each starts with the pinned file byte for byte.
#[allow(dead_code, unused_imports)]
mod stock_discover;
#[allow(dead_code, unused_imports)]
mod stock_tree;
// The unmodified checks.rs, for the package map Workspace::read builds; it
// names `crate::discover`, which is the crate's own.
#[allow(dead_code, unused_imports)]
mod stock_checks;
mod discover_reexport {
    pub use exact_governs::discover::*;
}
use discover_reexport as _;
// K's JSON replies, numbers read exactly (oracle/adapter/kjson.rs).
mod kjson;
use kjson::kjson;

// The batches, one module per family (oracle/fuzz/).
mod texts;
use texts::*;
mod trees;
use trees::*;
mod records;
use records::*;
mod workspaces;
use workspaces::*;
mod copies;
use copies::*;
mod sources;
use sources::*;
mod answers;
use answers::*;

#[link(name = "all", kind = "static")]
unsafe extern "C" {}
include!(concat!(env!("WORK_DIR"), "/abi/all.rs"));

#[derive(Clone)]
struct Rng(u64);

impl Rng {
    fn new(seed: u64) -> Self {
        Self(seed ^ 0x9e37_79b9_7f4a_7c15)
    }
    fn next_u64(&mut self) -> u64 {
        let mut z = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        self.0 = z;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
    fn usize(&mut self, n: usize) -> usize {
        if n <= 1 {
            0
        } else {
            (self.next_u64() as usize) % n
        }
    }
    fn bool(&mut self, num: usize, den: usize) -> bool {
        self.usize(den) < num
    }
    fn pick<'a, T>(&mut self, items: &'a [T]) -> &'a T {
        &items[self.usize(items.len())]
    }
}

struct KBuf {
    words: Vec<u64>,
    bytes: Vec<u8>,
    ev: Vec<u32>,
    output: Vec<u8>,
}

impl KBuf {
    fn new(words: usize, bytes: usize, output: usize) -> Self {
        Self {
            words: vec![0; words],
            bytes: vec![0; bytes],
            ev: vec![0; (words / 2).max(4096)],
            output: vec![0; output],
        }
    }

    fn call_io<F>(&mut self, command: u32, input: &Value, mut on_io: F) -> Value
    where
        F: FnMut(u32, &str) -> (u32, Vec<u8>),
    {
        let init_payload = serde_json::to_vec(input).unwrap();
        let mut op = command;
        let mut rc = 0u32;
        let mut payload = init_payload.clone();
        loop {
            let code = gv_step(
                op,
                rc,
                &payload,
                &mut self.words,
                &mut self.bytes,
                &mut self.ev,
                &mut self.output,
            )
            .unwrap_or_else(|e| panic!("K trap on cmd {command}: {e:?}"));
            if code == u64::MAX {
                let nw = self.words.len().saturating_mul(2);
                let nb = self.bytes.len().saturating_mul(2);
                let ne = self.ev.len().saturating_mul(2);
                let no = self.output.len().saturating_mul(2);
                self.words.resize(nw, 0);
                self.bytes.resize(nb, 0);
                self.ev.resize(ne, 0);
                self.output.resize(no, 0);
                op = command;
                rc = 0;
                payload = init_payload.clone();
                continue;
            }
            assert!(
                code != u64::MAX - 1,
                "K input refusal (~1) on cmd {command} for {input}"
            );
            let len = (code as u32) as usize;
            let req = (code >> 32) as u32;
            let data = &self.output[..len];
            if req == 0 {
                return kjson(data);
            }
            let name = std::str::from_utf8(data).unwrap();
            let (next_rc, next_bytes) = on_io(req, name);
            rc = next_rc;
            payload = next_bytes;
            op = 0;
        }
    }

    fn call(&mut self, command: u32, input: &Value) -> Value {
        self.call_io(command, input, |req, name| {
            panic!("unexpected IO req={req} name={name:?} on cmd {command}")
        })
    }
}

fn run_parallel<F>(name: &str, total: usize, threads: usize, worker: F) -> usize
where
    F: Fn(usize, usize, usize) -> Result<(), String> + Send + Sync,
{
    let t0 = Instant::now();
    let per = (total + threads - 1) / threads;
    let first_err: Arc<std::sync::Mutex<Option<String>>> = Arc::new(std::sync::Mutex::new(None));
    let done = Arc::new(AtomicUsize::new(0));
    thread::scope(|s| {
        for tid in 0..threads {
            let start = tid * per;
            let end = (start + per).min(total);
            if start >= end {
                continue;
            }
            let w = &worker;
            let err_slot = Arc::clone(&first_err);
            let done_ref = Arc::clone(&done);
            s.spawn(move || {
                if let Err(msg) = w(tid, start, end) {
                    let mut guard = err_slot.lock().unwrap();
                    if guard.is_none() {
                        *guard = Some(msg);
                    }
                } else {
                    done_ref.fetch_add(end - start, Ordering::Relaxed);
                }
            });
        }
    });
    if let Some(msg) = first_err.lock().unwrap().take() {
        eprintln!("FAIL [{name}]: {msg}");
        std::process::exit(1);
    }
    let ms = t0.elapsed().as_millis();
    let compared = done.load(Ordering::Relaxed);
    assert_eq!(compared, total, "a worker range was skipped");
    eprintln!("PASS [{name}]: {compared} inputs in {ms} ms");
    compared
}

/// A fresh scratch root per entry point and thread.
fn thread_root(work_dir: &Path, what: &str, tid: usize) -> PathBuf {
    let root = work_dir.join("fuzz-roots").join(format!("{what}-{tid}"));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    root
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut count = 1_000_000usize;
    let mut threads = 4usize;
    let mut filters: Vec<String> = Vec::new();
    let mut i = 0;
    while i < args.len() {
        if args[i] == "--count" && i + 1 < args.len() {
            count = args[i + 1].parse().unwrap();
            i += 2;
        } else if args[i] == "--threads" && i + 1 < args.len() {
            threads = args[i + 1].parse().unwrap();
            i += 2;
        } else {
            filters.push(args[i].clone());
            i += 1;
        }
    }
    let want = |name: &str| filters.is_empty() || filters.iter().any(|f| f == name);
    let work_dir = PathBuf::from(std::env::var("WORK_DIR").unwrap());
    let mut report = BTreeMap::new();
    if want("cite") {
        report.insert("cite_scan", fuzz_cite(count, threads));
    }
    if want("is_number") {
        report.insert("record_is_number", fuzz_is_number(count, threads));
    }
    if want("matches") {
        report.insert("pattern_and_touches", fuzz_matches(count, threads));
    }
    if want("relative") {
        report.insert("tree_relative", fuzz_relative(count, threads));
    }
    if want("record") {
        report.insert("record_parse", fuzz_record(count, threads));
    }
    if want("checks") {
        report.insert("checks_resolve", fuzz_checks(count, threads, &work_dir));
    }
    if want("copies") {
        report.insert("copied_read_copies", fuzz_copies(count, threads, &work_dir));
    }
    if want("owners") {
        report.insert("copied_owner", fuzz_owners(count, threads, &work_dir));
    }
    if want("discover_lex") {
        report.insert("discover_lex", fuzz_discover_lex(count, threads));
    }
    if want("ignore") {
        report.insert("tree_ignore", fuzz_ignore(count, threads, &work_dir));
    }
    if want("targets") {
        report.insert("discover_targets", fuzz_targets(count, threads, &work_dir));
    }
    if want("path_attribute") {
        report.insert("discover_path_attribute", fuzz_path_attribute(count, threads));
    }
    if want("workspace") {
        report.insert("checks_workspace_read", fuzz_workspace(count, threads, &work_dir));
    }
    if want("render") {
        report.insert("cli_render", fuzz_render(count, threads));
    }
    if want("run") {
        report.insert("cli_run", fuzz_run(count, threads, &work_dir));
    }
    println!("{}", serde_json::to_string(&report).unwrap());
}
