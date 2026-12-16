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

fn gen_cite_input(rng: &mut Rng, idx: usize) -> String {
    let prefixes = [
        "", " ", "\t", "\n", "\r\n", "(", "[", "`", ".", ",", ":", ";", "-", "_", "a", "Z", "0",
        "9", "é", "α", "한", "\u{00a0}", "\x00", "\x07", "\x1f", "LLP", "LLP ", "xLLP ", "_LLP ",
    ];
    let numbers = [
        "", "0", "12", "001", "0001", "1234", "12345", "0001.001", "0001.001.002", "0001.1",
        "0001.1234", "0001.", "0001..001", "0001.001.", "0001a", "0001_", "0001é", "0040.001",
        "9999.999", "0001.002.003.004",
    ];
    let sections = [
        "", " ", " §1", " §1.2", " §1.2.3", " §", " §a", " §1.", " D1", " D12", " D", " Da",
        " step 1", " step 12", " step ", " step  1", " step a", " A1", " B5", " Z99", " A",
        " a1", " A1.2", " §1a", " §1_", " D1_", " B5x", " §1é", "\t§1",
    ];
    let seps = [
        "", " ", ", ", ",", " , ", " and ", " or ", " AND ", " OR ", "; ", " / ", "\n", " and  ",
        " or  ", ", and ", ", or ", " and", " or",
    ];
    let mut s = String::with_capacity(96);
    if idx == 0 {
        return String::new();
    }
    let pieces = 1 + rng.usize(5);
    for _ in 0..pieces {
        s.push_str(rng.pick(&prefixes));
        if rng.bool(4, 5) {
            s.push_str(rng.pick(&["LLP ", "LLP  ", "LLP\t", "llp ", "LLP", "LLP\n"]));
            let chain = 1 + rng.usize(3);
            for c in 0..chain {
                if c > 0 {
                    s.push_str(rng.pick(&seps));
                }
                s.push_str(rng.pick(&numbers));
                s.push_str(rng.pick(&sections));
            }
        }
        s.push_str(rng.pick(&prefixes));
    }
    s
}

fn fuzz_cite(total: usize, threads: usize) -> usize {
    run_parallel("cite::scan", total, threads, |tid, start, end| {
        let mut rng = Rng::new(0x1111_0000_0000_0001u64 ^ (tid as u64).wrapping_mul(0x9e37));
        let mut out = vec![0u32; 4096];
        for idx in start..end {
            let text = gen_cite_input(&mut rng, idx);
            let rust = cite::scan(&text);
            if out.len() < text.len() + 16 {
                out.resize(text.len() + 16, 0);
            }
            let n = gv_scan(text.as_bytes(), &mut out)
                .map_err(|e| format!("idx={idx} K trap {e:?} on {text:?}"))? as usize;
            let k: Vec<cite::Cite> = out[..n]
                .chunks_exact(3)
                .map(|row| {
                    let [s, e, a] = [row[0] as usize, row[1] as usize, row[2] as usize];
                    cite::Cite {
                        number: text[s..e].into(),
                        section: (e < a).then(|| text[e + 1..a].into()),
                        start: s,
                        end: e,
                    }
                })
                .collect();
            if rust != k {
                return Err(format!("idx={idx} input={text:?}\n  rust={rust:?}\n  k   ={k:?}"));
            }
        }
        Ok(())
    })
}

fn gen_number_input(rng: &mut Rng, idx: usize) -> String {
    if idx == 0 {
        return String::new();
    }
    let segs = [
        "", "0", "1", "12", "001", "0001", "1234", "12345", "9999", "00a", "a000", "0000 ",
        " 0000", "٠١٢٣", "０１２３", "0_00", "-000", "+000", "\x00", "0001\n",
    ];
    let parts = 1 + rng.usize(5);
    let mut s = String::new();
    if rng.bool(1, 8) {
        s.push('.');
    }
    for i in 0..parts {
        if i > 0 {
            s.push_str(rng.pick(&[".", "..", "-", "/", " ", ""]));
        }
        if rng.bool(1, 3) {
            let len = rng.usize(7);
            for _ in 0..len {
                let b = b'0' + (rng.usize(10) as u8);
                s.push(b as char);
            }
        } else {
            s.push_str(rng.pick(&segs));
        }
    }
    if rng.bool(1, 8) {
        s.push('.');
    }
    s
}

fn fuzz_is_number(total: usize, threads: usize) -> usize {
    run_parallel("record::is_number", total, threads, |tid, start, end| {
        let mut rng = Rng::new(0x2222_0000_0000_0002u64 ^ (tid as u64).wrapping_mul(0x9e37));
        for idx in start..end {
            let s = gen_number_input(&mut rng, idx);
            let r = record::is_number(&s);
            let k = gv_is_number(s.as_bytes())
                .map_err(|e| format!("idx={idx} K trap {e:?} on {s:?}"))?;
            if r != k {
                return Err(format!("idx={idx} input={s:?} rust={r} k={k}"));
            }
        }
        Ok(())
    })
}

fn gen_path(rng: &mut Rng) -> String {
    let atoms = [
        "", "a", "ab", "b", "src", "cli", "governs", "lib.rs", "a-b", "a_b", ".", "..", "é",
        " ", "\x00", "vendor", "taffy", "taffyx",
    ];
    let mut s = String::new();
    if rng.bool(1, 6) {
        s.push('/');
    }
    let segs = rng.usize(5);
    for i in 0..segs {
        if i > 0 {
            s.push_str(rng.pick(&["/", "//", ""]));
        }
        s.push_str(rng.pick(&atoms));
    }
    let trails = rng.usize(4);
    for _ in 0..trails {
        if rng.bool(1, 2) {
            s.push('/');
        }
    }
    s
}

fn fuzz_matches(total: usize, threads: usize) -> usize {
    run_parallel("pattern+touches (gv_matches)", total, threads, |tid, start, end| {
        let mut rng = Rng::new(0x3333_0000_0000_0003u64 ^ (tid as u64).wrapping_mul(0x9e37));
        for idx in start..end {
            let a = gen_path(&mut rng);
            let p = if rng.bool(1, 3) {
                let mut q = a.trim_end_matches('/').to_string();
                q.push_str(rng.pick(&["", "/", "/x", "/x/y", "x", "//"]));
                q
            } else {
                gen_path(&mut rng)
            };
            let pat = Pattern { text: a.clone(), line: 1 };
            let copy = GvCopy {
                path: a.clone(),
                from: String::new(),
                oracle: String::new(),
                check: String::new(),
                gate: false,
                file: String::new(),
            };
            let checks = [
                (0u32, pat.is_dir(), gv_matches(a.as_bytes(), b"", 0)),
                (1u32, pat.contains(&p), gv_matches(a.as_bytes(), p.as_bytes(), 1)),
                (2u32, pat.within(&p), gv_matches(a.as_bytes(), p.as_bytes(), 2)),
                (3u32, copy.touches(&p), gv_matches(a.as_bytes(), p.as_bytes(), 3)),
            ];
            for (op, r, kr) in checks {
                let k = kr.map_err(|e| format!("idx={idx} op={op} K trap {e:?} a={a:?} p={p:?}"))?;
                if r != k {
                    return Err(format!("idx={idx} op={op} a={a:?} p={p:?} rust={r} k={k}"));
                }
            }
        }
        Ok(())
    })
}

fn gen_fs_path(rng: &mut Rng) -> String {
    let segs = ["", "repo", "repo2", "a", "b", "c", ".", "..", "x y", "é", "a.b", "..a"];
    let mut s = String::new();
    if rng.bool(3, 4) {
        s.push('/');
    }
    if rng.bool(1, 10) {
        s.push('/');
    }
    let n = rng.usize(5);
    for i in 0..n {
        if i > 0 {
            s.push_str(rng.pick(&["/", "//"]));
        }
        s.push_str(rng.pick(&segs));
    }
    if rng.bool(1, 4) {
        s.push('/');
    }
    s
}

fn fuzz_relative(total: usize, threads: usize) -> usize {
    run_parallel("tree::relative", total, threads, |tid, start, end| {
        let mut rng = Rng::new(0x4444_0000_0000_0004u64 ^ (tid as u64).wrapping_mul(0x9e37));
        let mut kbuf = KBuf::new(8192, 65536, 8192);
        for idx in start..end {
            let root = gen_fs_path(&mut rng);
            let cwd = if rng.bool(1, 2) {
                format!("{}{}", root.trim_end_matches('/'), rng.pick(&["", "/a", "/a/b", "/..", "2"]))
            } else {
                gen_fs_path(&mut rng)
            };
            let target = gen_fs_path(&mut rng);
            let r = tree::relative(Path::new(&root), Path::new(&cwd), &target);
            let kv = kbuf.call(3, &json!([root, cwd, target]));
            let k: Option<String> = serde_json::from_value(kv).unwrap();
            if r != k {
                return Err(format!(
                    "idx={idx} root={root:?} cwd={cwd:?} target={target:?}\n  rust={r:?}\n  k   ={k:?}"
                ));
            }
        }
        Ok(())
    })
}

fn gen_md_doc(rng: &mut Rng) -> (String, String) {
    let filenames = [
        "llp/0001-alpha.rfc.md",
        "llp/0002-beta.research.md",
        "llp/0001.001-sub-item.rfc.md",
        "llp/0003-gamma.md",
        "llp/README.md",
        "llp/0001-Bad.rfc.md",
        "llp/0001-.rfc.md",
        "llp/0001-a--b.rfc.md",
        "llp/0001-a-.rfc.md",
        "llp/0001--a.rfc.md",
        "llp/bad.rfc.md",
        "0001-no-dir.rfc.md",
        "llp/0004-delta.rfc.md",
        "llp/0001.001.002-deep.rfc.md",
    ];
    let file = (*rng.pick(&filenames)).to_string();
    let nl = *rng.pick(&["\n", "\r\n"]);
    let ws = ["", " ", "  ", "\t", "\u{00a0}", "\u{2003}", "\u{3000}", "\u{0085}"];
    let mut text = String::with_capacity(512);

    if rng.bool(1, 4) {
        text.push_str(rng.pick(&["", "   ", "\u{00a0}", "preamble", "---"]));
        text.push_str(nl);
    }
    let title_kind = rng.usize(7);
    match title_kind {
        0 => {}
        1 => text.push_str(&format!("# LLP 0001: Title{nl}")),
        2 => text.push_str(&format!("# LLP 0002: Research{nl}")),
        3 => text.push_str(&format!("# LLP 0001.001: Sub: colon{nl}")),
        4 => text.push_str(&format!(
            "{}# LLP {}: {}{}{nl}",
            rng.pick(&ws),
            rng.pick(&["0001", "0002", "0003", "0001.001", "999", "0001a", ""]),
            rng.pick(&["", "Title", "   ", "Title with é"]),
            rng.pick(&ws),
        )),
        5 => text.push_str(&format!("# Not an LLP{nl}")),
        _ => text.push_str(&format!("## LLP 0001: Wrong heading level{nl}")),
    }
    if rng.bool(1, 2) {
        text.push_str(nl);
    }

    let labels = [
        "Type",
        "Status",
        "Governs",
        "Supersedes",
        "Superseded by",
        "Date",
        "Unknown",
        "type",
    ];
    let meta_count = rng.usize(7);
    for _ in 0..meta_count {
        let lbl = *rng.pick(&labels);
        let val = match lbl {
            "Type" => *rng.pick(&["RFC", "Research", "Decision", "", "rfc", " RFC ", "RFC\u{00a0}"]),
            "Status" => *rng.pick(&[
                "Draft",
                "Accepted",
                "Implemented",
                "Superseded",
                "Rejected",
                "Closed",
                "Open",
                "Active",
                "",
                "Draft — note",
                "Accepted (2026)",
                "Bogus",
                "  Draft  ",
            ]),
            "Governs" => *rng.pick(&[
                "`src/`",
                "`src/`, `cli/governs/`",
                "`src/lib.rs`, `README.md`",
                "`src/` (core), `tests/`",
                "none",
                "`/abs/`",
                "`../up`",
                "`a//b`",
                "`./dot`",
                "`src` and `unclosed",
                "``",
                "` `",
                "`src/\\x`",
                "`a/./b`",
                "`a/../b`",
                "",
                "unquoted",
            ]),
            "Supersedes" | "Superseded by" => *rng.pick(&[
                "`0001`",
                "`0001`, `0002`",
                "`0001.001`",
                "LLP 0001",
                "`bad`",
                "`0001` `unclosed",
                "none",
                "``",
                "",
            ]),
            _ => *rng.pick(&["foo", "`bar`", ""]),
        };
        let fmt = rng.usize(5);
        match fmt {
            0..=2 => text.push_str(&format!("**{lbl}:** {val}{nl}")),
            3 => text.push_str(&format!("**{lbl}:**{val}{nl}")),
            _ => text.push_str(&format!("{}**{lbl}:**{}{val}{}{nl}", rng.pick(&ws), rng.pick(&ws), rng.pick(&ws))),
        }
    }

    if rng.bool(3, 4) {
        text.push_str(nl);
        text.push_str(rng.pick(&[
            "## Properties",
            "## Properties ",
            "## Properties\u{00a0}",
            "## properties",
            "### Properties",
            "## Other",
        ]));
        text.push_str(nl);
        if rng.bool(1, 2) {
            text.push_str(nl);
        }
        if rng.bool(4, 5) {
            text.push_str(rng.pick(&[
                "| Id | Statement | Check | Status |",
                "| Id | Statement | Check | Status | Extra |",
                "| Name | Statement | Check | Status |",
                "| Id | Statement | Check |",
                "Id | Statement | Check | Status",
                "| Id | Statement | Check | Status",
                "not a table",
            ]));
            text.push_str(nl);
            text.push_str(rng.pick(&[
                "| --- | --- | --- | --- |",
                "|---|---|---|---|",
                "|:---|:---:|---:|---|",
                "| --- | --- |",
                "| a | b | c | d |",
                "",
            ]));
            text.push_str(nl);
            let rows = rng.usize(5);
            for _ in 0..rows {
                let id_cell = *rng.pick(&[
                    "`0001/one`",
                    "`0001/two`",
                    "`0002/sub-1`",
                    "`0001.001/a`",
                    "`0001/Bad`",
                    "`0001/`",
                    "`0001/a--b`",
                    "0001/one",
                    "``",
                    "",
                ]);
                let stmt = *rng.pick(&[
                    "It holds.",
                    "Statement with é.",
                    "",
                    "   ",
                    "\u{00a0}",
                ]);
                let st = *rng.pick(&[
                    "holds",
                    "fails",
                    "unmeasured",
                    "`holds`",
                    "Holds",
                    "bad",
                    "",
                    " holds ",
                    "\u{00a0}holds\u{00a0}",
                ]);
                let chk = *rng.pick(&[
                    "`cargo test -p exact-governs`",
                    "—",
                    "-",
                    "",
                    "`cargo test` (fast)",
                    "`unclosed",
                    "cargo test",
                    "``",
                    "`a` and `b`",
                    "`cargo test | head`",
                    "none",
                ]);
                let row_fmt = rng.usize(5);
                match row_fmt {
                    0..=2 => text.push_str(&format!("| {id_cell} | {stmt} | {chk} | {st} |{nl}")),
                    3 => text.push_str(&format!("| {id_cell} | {stmt} | {chk} |{nl}")),
                    _ => text.push_str(&format!("| {id_cell} | {stmt} | {chk} | {st} | extra |{nl}")),
                }
            }
        }
        if rng.bool(1, 4) {
            text.push_str(&format!("{nl}## Notes{nl}| x | y | z |{nl}"));
        }
    }
    (file, text)
}

fn record_to_json(rec: &Record) -> Value {
    let docs: Vec<Value> = rec
        .documents
        .iter()
        .map(|d| {
            json!({
                "number": d.number,
                "file": d.file,
                "title": d.title,
                "stated": d.stated,
                "stub": d.stub,
                "governs": d.governs.iter().map(|p| json!({"text": p.text, "line": p.line})).collect::<Vec<_>>(),
                "supersedes": d.supersedes,
                "superseded_by": d.superseded_by,
                "properties": d.properties.iter().map(|p| json!({
                    "id": p.id,
                    "statement": p.statement,
                    "check": p.check,
                    "status": p.status,
                    "line": p.line,
                })).collect::<Vec<_>>(),
            })
        })
        .collect();
    let probs: Vec<Value> = rec
        .problems
        .iter()
        .map(|p| {
            json!({
                "range": {
                    "file": p.range.file,
                    "start": p.range.start,
                    "end": p.range.end,
                    "line": p.range.line,
                    "column": p.range.column,
                },
                "message": p.message,
            })
        })
        .collect();
    // `index` is the private `by_number`: for a record just parsed, each
    // document's number and its place (Record::parse inserts, then pushes).
    let index: serde_json::Map<String, Value> =
        rec.documents.iter().enumerate().map(|(i, d)| (d.number.clone(), json!(i))).collect();
    json!({"documents": docs, "problems": probs, "index": index})
}

fn fuzz_record(total: usize, threads: usize) -> usize {
    run_parallel("record::Record::parse", total, threads, |tid, start, end| {
        let mut rng = Rng::new(0x5555_0000_0000_0005u64 ^ (tid as u64).wrapping_mul(0x9e37));
        let mut kbuf = KBuf::new(65536, 262144, 65536);
        for idx in start..end {
            let nfiles = if rng.bool(3, 4) { 1 } else { 2 + rng.usize(2) };
            let mut files = Vec::with_capacity(nfiles);
            for _ in 0..nfiles {
                files.push(gen_md_doc(&mut rng));
            }
            let rust = record_to_json(&Record::parse(&files));
            let k = kbuf.call(1, &json!(files));
            if rust != k {
                return Err(format!("idx={idx} files={files:?}\n  rust={rust}\n  k   ={k}"));
            }
        }
        Ok(())
    })
}

fn make_fuzz_workspace(dir: &Path) {
    let _ = std::fs::remove_dir_all(dir);
    std::fs::create_dir_all(dir.join("alpha/src/bin")).unwrap();
    std::fs::create_dir_all(dir.join("alpha/tests")).unwrap();
    std::fs::create_dir_all(dir.join("beta/src")).unwrap();
    std::fs::write(
        dir.join("Cargo.toml"),
        "[workspace]\nmembers = [\"alpha\", \"beta\"]\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("alpha/Cargo.toml"),
        "[package]\nname = \"alpha-pkg\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("alpha/src/lib.rs"),
        "#[cfg(test)]\nmod tests {\n    #[test]\n    fn alpha_one() {}\n    #[test]\n    #[ignore]\n    fn alpha_slow() {}\n}\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("alpha/src/bin/tool.rs"),
        "#[test]\nfn bin_check() {}\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("alpha/tests/integ.rs"),
        "#[test]\nfn integ_pass() {}\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("beta/Cargo.toml"),
        "[package]\nname = \"beta-pkg\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("beta/src/lib.rs"),
        "#[test]\nfn beta_only() {}\n",
    )
    .unwrap();
}

fn gen_cargo_piece(rng: &mut Rng) -> String {
    let heads = [
        "cargo test",
        "cargo test -p alpha-pkg",
        "cargo test --package alpha-pkg",
        "cargo test --package=alpha-pkg",
        "cargo test -p beta-pkg",
        "cargo test -p missing-pkg",
        "cargo test --workspace",
        "cargo nextest run -p alpha-pkg",
        "cargo check -p alpha-pkg",
        "bun test",
        "npm test",
        "",
        "   ",
        "cargo",
        "cargo test -p",
    ];
    let flags = [
        "",
        " --lib",
        " --bin tool",
        " --bin=tool",
        " --bin nope",
        " --bin",
        " --bins",
        " --test integ",
        " --test=integ",
        " --test nope",
        " --test",
        " --tests",
        " --all-targets",
        " --doc",
        " --ignored",
        " --include-ignored",
        " --exact",
        " --nocapture",
        " --quiet",
        " -q",
        " --release",
        " --offline",
        " --locked",
        " --features foo",
        " --features=foo",
        " --no-default-features",
        " --all-features",
        " --target x86_64",
        " --manifest-path Cargo.toml",
        " --color always",
        " --unknown-flag",
        " --skip alpha_one",
        " --skip=alpha_one",
        " --skip",
    ];
    let filters = [
        "",
        " alpha_one",
        " alpha_slow",
        " alpha_on",
        " tests::alpha_one",
        " bin_check",
        " integ_pass",
        " beta_only",
        " missing_test",
        " 'alpha_one'",
        " \"alpha_one\"",
        " --",
        " -- --exact",
        " -- --ignored",
        " -- --include-ignored",
        " -- --skip alpha_one",
        " -- --nocapture",
        " -- alpha_one",
        " -- --test-threads=1",
        " -- --test-threads 1",
    ];
    let mut s = (*rng.pick(&heads)).to_string();
    let nf = rng.usize(4);
    for _ in 0..nf {
        s.push_str(rng.pick(&flags));
    }
    let nk = rng.usize(3);
    for _ in 0..nk {
        s.push_str(rng.pick(&filters));
    }
    if rng.bool(1, 12) {
        s.push_str(rng.pick(&["\t", "\u{00a0}", " 'unclosed", " \"unclosed", " \\", "\n"]));
    }
    s
}

fn gen_cargo_cmd(rng: &mut Rng) -> String {
    let pieces = 1 + rng.usize(3);
    let mut s = gen_cargo_piece(rng);
    for _ in 1..pieces {
        s.push_str(rng.pick(&[" && ", " ; ", " | ", " || ", " & ", ";", "&&"]));
        s.push_str(&gen_cargo_piece(rng));
    }
    s
}

/// A file name as K reads it: a string, or its bytes when not UTF-8.
fn os_value(name: &std::ffi::OsStr) -> Value {
    use std::os::unix::ffi::OsStrExt;
    match name.to_str() {
        Some(s) => json!(s),
        None => json!(name.as_bytes()),
    }
}

fn io_real(root: &Path, op: u32, name: &str) -> (u32, Vec<u8>) {
    let path = root.join(name);
    let resp: std::io::Result<Vec<u8>> = match op {
        1 => std::fs::read(path),
        2 => std::fs::read_dir(path).map(|d| {
            let entries: Vec<_> = d
                .map(|e| match e {
                    Ok(e) => {
                        let kind = match e.file_type() {
                            Ok(t) if t.is_file() => 1,
                            Ok(t) if t.is_dir() => 2,
                            _ => 3,
                        };
                        json!([kind, os_value(&e.file_name())])
                    }
                    Err(e) => json!([4, e.to_string()]),
                })
                .collect();
            serde_json::to_vec(&entries).unwrap()
        }),
        3 => {
            return (
                match path.metadata() {
                    Ok(m) if m.is_dir() => 2,
                    Ok(m) if m.is_file() => 1,
                    Ok(_) => 3,
                    Err(_) => 0,
                },
                vec![],
            )
        }
        4..=6 => {
            let mut git = std::process::Command::new("git");
            git.arg("-C").arg(root);
            match op {
                4 => git.args(["rev-parse", "--show-prefix"]),
                5 => git.args(["check-ignore", "-q", "."]),
                _ => git
                    .args(["--literal-pathspecs", "ls-files", "-z", "--cached", "--others", "--exclude-standard", "--"])
                    .arg(name),
            };
            return match git.output() {
                Ok(o) => (o.status.code().unwrap_or(-1) as u32, o.stdout),
                Err(_) => (255, vec![]),
            };
        }
        _ => panic!("unexpected io op {op}"),
    };
    match resp {
        Ok(v) => (0, v),
        Err(e) => (
            if e.kind() == std::io::ErrorKind::NotFound { 1 } else { 2 },
            e.to_string().into_bytes(),
        ),
    }
}

fn fuzz_checks(total: usize, threads: usize, work_dir: &Path) -> usize {
    let ws_dir = work_dir.join("fuzz-ws");
    make_fuzz_workspace(&ws_dir);
    let ws_dir_arc = Arc::new(ws_dir);

    run_parallel("checks::Workspace::resolve+resolve_piece", total, threads, |tid, start, end| {
        let mut rng = Rng::new(0x6666_0000_0000_0006u64 ^ (tid as u64).wrapping_mul(0x9e37));
        let ws = Workspace::read(&ws_dir_arc).unwrap();
        let mut kbuf = KBuf::new(1 << 18, 1 << 21, 1 << 16);
        let mut base = PathBuf::new();
        let init = kbuf.call_io(15, &json!(ws_dir_arc.as_path()), |req, name| {
            if req == 7 {
                base = PathBuf::from(name);
                (0, vec![])
            } else {
                io_real(&base, req, name)
            }
        });
        assert!(init.is_object(), "workspace init failed: {init}");

        for idx in start..end {
            let use_piece = (idx & 1) == 0;
            let cmd = if use_piece {
                gen_cargo_piece(&mut rng)
            } else {
                gen_cargo_cmd(&mut rng)
            };
            let rust = if use_piece {
                ws.resolve_piece(&cmd)
            } else {
                ws.resolve(&cmd)
            };
            let op = if use_piece { 105 } else { 104 };
            let mut base2 = ws_dir_arc.as_path().to_owned();
            let kv = kbuf.call_io(op, &json!(cmd), |req, name| {
                if req == 7 {
                    base2 = PathBuf::from(name);
                    (0, vec![])
                } else {
                    io_real(&base2, req, name)
                }
            });
            let k = match kv.as_str() {
                Some(e) => Err(e.to_string()),
                None => {
                    if !kv.is_null() {
                        return Err(format!("idx={idx} non-null non-str K result: {kv}"));
                    }
                    Ok(())
                }
            };
            if rust != k {
                return Err(format!(
                    "idx={idx} op={op} cmd={cmd:?}\n  rust={rust:?}\n  k   ={k:?}"
                ));
            }
        }
        Ok(())
    })
}

fn gen_toml_val(rng: &mut Rng, depth: usize) -> String {
    let choice = if depth >= 3 { rng.usize(10) } else { rng.usize(13) };
    match choice {
        0 => "\"hello\"".into(),
        1 => "\"a\\nb\\t\\\\\\\"\\u0041\"".into(),
        2 => "'literal\\nstring'".into(),
        3 => "\"\"\"multi\nline\"\"\"".into(),
        4 => concat!("'", "''multi\nlit''", "'").into(),
        5 => "true".into(),
        6 => "false".into(),
        7 => (*rng.pick(&[
            "0", "42", "-7", "+5", "1_000", "0x1f", "0o77", "0b1010",
            // Each side of i64, u64, i128 and u128, where toml's visitors differ.
            "9223372036854775807", "9223372036854775808", "-9223372036854775808", "-9223372036854775809",
            "18446744073709551615", "18446744073709551616", "0xffff_ffff_ffff_ffff", "+18446744073709551615",
            "170141183460469231731687303715884105727", "170141183460469231731687303715884105728",
            "-170141183460469231731687303715884105728", "-170141183460469231731687303715884105729",
            "340282366920938463463374607431768211455", "340282366920938463463374607431768211456",
        ])).into(),
        8 => (*rng.pick(&["3.14", "-0.5", "1e10", "1.5e-2", "inf", "nan", "-inf", "1e300", "1e400", "-1e400", "5e-324", "2e-400", "-0.0", "1.7976931348623157e308", "1.7976931348623159e308"])).into(),
        9 => (*rng.pick(&["\"src/\"", "\"src/lib.rs\"", "\"\"", "2026-12-15"])).into(),
        10 => {
            let n = rng.usize(4);
            let mut s = String::from("[");
            for i in 0..n {
                if i > 0 {
                    s.push_str(rng.pick(&[", ", ",\n", ","]));
                }
                s.push_str(&gen_toml_val(rng, depth + 1));
            }
            if rng.bool(1, 3) && n > 0 {
                s.push(',');
            }
            s.push(']');
            s
        }
        11 => {
            let n = rng.usize(3);
            let mut s = String::from("{ ");
            for i in 0..n {
                if i > 0 {
                    s.push_str(", ");
                }
                let k = *rng.pick(&["path", "owner", "a", "b", "k1"]);
                s.push_str(k);
                s.push_str(" = ");
                s.push_str(&gen_toml_val(rng, depth + 1));
            }
            s.push_str(" }");
            s
        }
        12 if rng.bool(1, 2) => {
            // The key toml reserves for datetimes (AUDIT.md finding 2): its
            // value as a string toml_datetime may or may not parse, or any
            // value, alone or before or after another key.
            let value = if rng.bool(3, 4) {
                (*rng.pick(&[
                    "'1979-05-27'", "'1979-05-27T07:32:00Z'", "'1979-05-27T07:32:00.1200+05:45'", "'07:32'", "'07:32:00.5'",
                    "'1979-05-27 07:32'", "'1979-02-29'", "'2000-02-29'", "'1979-02-30'", "'1979-13-01'", "'1979-05-27 07:32:61'",
                    "'x'", "''", "'z0'", "'1979-05-27T'", "'1979-05-27t07:32Z'", "'1979-05-27T07:32+24:00'", "'24:00'", "'7:32'",
                    "'1979-05-27T07:32:00.'", "'1979-05-27T07:32:00-00:00'", "'19790-05-27'", "'1979-05-27T07:32:00.1234567891Z'",
                    "'1979-05-27 junk'", "'1979-05-27T07:32:00Zjunk'", "'1979-05-27T07:32:00+05:45:00'", "' 1979-05-27'",
                    "'1979-05-27 '", "'0000-01-01'", "'9999-12-31T23:59:60Z'", "'1979-05-27T07:32:00z'", "'07:32:00Z'",
                    "'1979-05'", "'1979'", "'-1979-05-27'", "'+07:32'", "'1979-05-27T25:00'", "'07:60'", "'07:32:00.'",
                    "'1979-05-27T07:32:00.000'", "'1900-02-29'", "'2100-02-29'", "'2400-02-29'", "'1979-05-27_07:32'",
                ])).to_string()
            } else {
                gen_toml_val(rng, depth + 1)
            };
            let key = "'$__toml_private_datetime'";
            match rng.usize(4) {
                0 => format!("{{ {key} = {value} }}"),
                1 => format!("{{ {key} = {value}, a = 1 }}"),
                2 => format!("{{ '!' = 1, {key} = {value} }}"),
                _ => format!("{{ {key} = {value}, n = 99999999999999999999 }}"),
            }
        }
        _ => (*rng.pick(&["\"unclosed", "tru", "[1, 2", "{a = 1", "= 1", ""])).into(),
    }
}

fn gen_copied_toml(rng: &mut Rng) -> Vec<u8> {
    if rng.bool(1, 20) {
        return vec![b'[', b'[', b'c', b'o', b'p', b'y', b']', b']', b'\n', 0xff, 0xfe];
    }
    let mut s = String::new();
    if rng.bool(1, 6) {
        // A copy written as a sequence: serde's derive takes the fields in
        // declaration order (AUDIT.md finding 2, C0 to C2).
        let mut rows = Vec::new();
        for _ in 0..1 + rng.usize(2) {
            let mut items = Vec::new();
            for i in 0..rng.usize(8) {
                items.push(if rng.bool(1, 4) {
                    gen_toml_val(rng, 2)
                } else if i == 4 {
                    rng.pick(&["true", "false"]).to_string()
                } else {
                    rng.pick(&["'p'", "'src/'", "'f'", "'o'", "'c'"]).to_string()
                });
            }
            rows.push(if rng.bool(1, 4) { "{path='q',from='f',oracle='o',check='c',gate=false}".to_string() } else { format!("[{}]", items.join(", ")) });
        }
        s.push_str(&format!("copy = [{}]\n", rows.join(", ")));
        return s.into_bytes();
    }
    let blocks = rng.usize(3);
    for _ in 0..blocks {
        let hdr = *rng.pick(&["[[copy]]", "[copy]", "[[other]]", "copy = []", "copy = 1", ""]);
        if !hdr.is_empty() {
            s.push_str(hdr);
            s.push('\n');
        }
        let fields = ["path", "from", "oracle", "check", "gate", "extra"];
        for &f in &fields {
            if rng.bool(4, 5) {
                s.push_str(f);
                s.push_str(" = ");
                if rng.bool(4, 5) {
                    if f == "gate" {
                        s.push_str(rng.pick(&["true", "false"]));
                    } else {
                        s.push_str(rng.pick(&[
                            "\"src/\"",
                            "\"exact2/a\"",
                            "\"oracle\"",
                            "\"cargo test\"",
                            "'lit'",
                        ]));
                    }
                } else {
                    s.push_str(&gen_toml_val(rng, 1));
                }
                s.push('\n');
            }
        }
        if rng.bool(1, 6) {
            s.push_str(rng.pick(&["# comment\n", "path = \"dup\"\n", "bad line\n", "\r\n"]));
        }
    }
    s.into_bytes()
}

fn gen_owners_toml(rng: &mut Rng) -> Vec<u8> {
    if rng.bool(1, 20) {
        return vec![b'a', b'=', b'"', 0x80, b'"'];
    }
    let mut s = String::new();
    let sections = 1 + rng.usize(4);
    for i in 0..sections {
        let hdr = match rng.usize(6) {
            0 => String::new(),
            1 => format!("[team_{i}]\n"),
            2 => format!("[area.sub_{i}]\n"),
            3 => "[[entry]]\n".into(),
            4 => "[\"quoted.key\"]\n".into(),
            _ => "[bad header\n".into(),
        };
        s.push_str(&hdr);
        let nk = rng.usize(4);
        for _ in 0..nk {
            let key = *rng.pick(&["path", "paths", "owner", "note", "a.b", "'k'", "\"k2\"", "'$__toml_private_datetime'"]);
            s.push_str(key);
            s.push_str(" = ");
            if key == "path" && rng.bool(3, 4) {
                s.push_str(rng.pick(&["\"src/\"", "\"src/lib.rs\"", "\"cli/\"", "\"\""]));
            } else if key == "paths" && rng.bool(3, 4) {
                s.push_str(rng.pick(&["[\"src/\", \"cli/\"]", "[\"src/lib.rs\"]", "[]"]));
            } else {
                s.push_str(&gen_toml_val(rng, 1));
            }
            s.push('\n');
        }
    }
    s.into_bytes()
}

/// Byte edits over a generated document: insert, delete or replace with a
/// byte that matters to TOML, a control byte, a multi-byte scalar or an
/// invalid UTF-8 byte, so syntax errors of every kind are reached.
fn mutate_bytes(rng: &mut Rng, raw: &mut Vec<u8>) {
    const BYTES: &[u8] = b"[]{}=,.\"'#\\\n\r\t -_+:0123456789aeinftruzTZx\x00\x01\x7f\x08\x0c\x1b\xc3\xa9\xff\x80\xe2";
    let edits = 1 + rng.usize(3);
    for _ in 0..edits {
        let at = rng.usize(raw.len() + 1);
        match rng.usize(3) {
            0 => raw.insert(at, *rng.pick(BYTES)),
            1 if at < raw.len() => {
                raw.remove(at);
            }
            _ if at < raw.len() => raw[at] = *rng.pick(BYTES),
            _ => raw.push(*rng.pick(BYTES)),
        }
    }
}

fn copies_json(copies: &[GvCopy], malformed: &[exact_governs::copied::Malformed]) -> Value {
    json!([
        copies.iter().map(|c| json!({
            "path": c.path, "from": c.from, "oracle": c.oracle,
            "check": c.check, "gate": c.gate, "file": c.file,
        })).collect::<Vec<_>>(),
        malformed.iter().map(|m| json!({"file": m.file, "message": m.message})).collect::<Vec<_>>(),
    ])
}

fn owner_json(owner: exact_governs::copied::Owner) -> Value {
    use exact_governs::copied::Owner;
    match owner {
        Owner::Absent => json!(["absent", null]),
        Owner::Malformed(m) => json!(["malformed", {"file": m.file, "message": m.message}]),
        Owner::Entry(e) => json!(["entry", e]),
    }
}

fn k_owner_json(mut v: Value) -> Value {
    match v["map"].as_str().unwrap() {
        "absent" => json!(["absent", null]),
        "malformed" => json!(["malformed", v["error"].take()]),
        _ => json!(["entry", v["entry"].take()]),
    }
}

fn fuzz_copies(total: usize, threads: usize, work_dir: &Path) -> usize {
    run_parallel("copied::read_copies", total, threads, |tid, start, end| {
        let mut rng = Rng::new(0x7777_0000_0000_0007u64 ^ (tid as u64).wrapping_mul(0x9e37));
        let mut kbuf = KBuf::new(65536, 262144, 65536);
        let root = thread_root(work_dir, "copies", tid);
        std::fs::create_dir_all(root.join("copied")).unwrap();
        let dir_json = serde_json::to_vec(&json!([[1, "a.toml"]])).unwrap();
        for idx in start..end {
            let mut raw = gen_copied_toml(&mut rng);
            if rng.bool(1, 2) {
                mutate_bytes(&mut rng, &mut raw);
            }
            std::fs::write(root.join("copied/a.toml"), &raw).unwrap();
            let (copies, malformed) = exact_governs::copied::read_copies(&root);
            let r = copies_json(&copies, &malformed);
            let k = kbuf.call_io(9, &json!(null), |req, _| match req {
                2 => (0, dir_json.clone()),
                1 => (0, raw.clone()),
                _ => panic!("unexpected req {req}"),
            });
            if r != k {
                return Err(format!(
                    "copies idx={idx} input={:?}\n  rust={r}\n  k   ={k}",
                    String::from_utf8_lossy(&raw)
                ));
            }
        }
        Ok(())
    })
}

fn fuzz_owners(total: usize, threads: usize, work_dir: &Path) -> usize {
    run_parallel("copied::owner", total, threads, |tid, start, end| {
        let mut rng = Rng::new(0x7777_0000_0000_0017u64 ^ (tid as u64).wrapping_mul(0x9e37));
        let mut kbuf = KBuf::new(65536, 262144, 65536);
        let root = thread_root(work_dir, "owners", tid);
        for idx in start..end {
            let mut raw = gen_owners_toml(&mut rng);
            if rng.bool(1, 2) {
                mutate_bytes(&mut rng, &mut raw);
            }
            let path = *rng.pick(&["src/lib.rs", "src/a/b.rs", "cli/main.rs", "src", "cli", "other.rs", ""]);
            std::fs::write(root.join("owners.toml"), &raw).unwrap();
            let r = owner_json(exact_governs::copied::owner(&root, path));
            let k = k_owner_json(kbuf.call_io(10, &json!(path), |req, _| match req {
                1 => (0, raw.clone()),
                _ => panic!("unexpected req {req}"),
            }));
            if r != k {
                return Err(format!(
                    "owner idx={idx} path={path:?} input={:?}\n  rust={r}\n  k   ={k}",
                    String::from_utf8_lossy(&raw)
                ));
            }
        }
        Ok(())
    })
}

fn gen_rust_src(rng: &mut Rng) -> String {
    let frags = [
        " ", "\t", "\n", "\r\n", "\u{00a0}", "\u{2003}",
        "fn", "mod", "pub", "async", "unsafe", "test_1", "_foo", "αβ", "café", "r#fn",
        "{", "}", ";", "(", ")", "::", "=>",
        "#[test]", "#[ignore]", "#[path = \"a.rs\"]", "#[cfg(test)]", "#[a[b]]", "#[a = \"x\\\"y]\"]",
        "#![allow(unused)]", "#![a[b]]", "#[unclosed", "#![unclosed", "#", "#!",
        "// line comment\n", "// eof comment", "/* block */", "/* nested /* inner */ outer */", "/* unclosed", "/*",
        "\"str\"", "\"esc\\\"quote\"", "\"unclosed\\", "\"unclosed",
        "b\"bytes\"", "c\"cstr\"", "r\"raw\"", "r#\"raw \" #\"#", "br##\"x\"##", "cr\"y\"", "r#\"unclosed",
        "r#ident", "b'a'", "'a'", "'\\''", "'\\n'", "'\\u{1f600}'", "'static", "'a", "'",
        "\"\\é\"", "'\\é'", "'\\", "#[é", "#[a = \"\\é\"]",
        "0", "42", "@", "$",
    ];
    let n = 1 + rng.usize(10);
    let mut s = String::with_capacity(128);
    for _ in 0..n {
        s.push_str(rng.pick(&frags));
    }
    s
}

fn fuzz_discover_lex(total: usize, threads: usize) -> usize {
    run_parallel("discover::lex", total, threads, |tid, start, end| {
        let mut rng = Rng::new(0x8888_0000_0000_0008u64 ^ (tid as u64).wrapping_mul(0x9e37));
        let mut kbuf = KBuf::new(65536, 262144, 65536);
        for idx in start..end {
            let src = gen_rust_src(&mut rng);
            let r: Vec<(u32, String)> = stock_discover::oracle_lex(&src);
            let kv = kbuf.call(13, &json!(src));
            let k: Vec<(u32, String)> = serde_json::from_value(kv).unwrap();
            if r != k {
                return Err(format!("idx={idx} src={src:?}\n  rust={r:?}\n  k   ={k:?}"));
            }
        }
        Ok(())
    })
}

fn gen_gitignore(rng: &mut Rng) -> (String, String) {
    let lines = [
        "", " ", "\u{00a0}", "target", "target/", "  target/  ", "\u{00a0}target/\u{00a0}",
        "*.rs", "*.tmp/", "*", "*/", "*a*b", "*a/b", "*a?b", "*a[b]",
        "!keep", "#comment", "a/b", "a?b", "a[b]", "a*b", "foo.bar", "foo.bar/",
        ".hidden", "sub/dir/", "name//",
    ];
    let n = rng.usize(6);
    let mut text = String::new();
    for i in 0..n {
        if i > 0 {
            text.push_str(rng.pick(&["\n", "\r\n"]));
        }
        text.push_str(rng.pick(&lines));
    }
    let name = (*rng.pick(&[
        "target", ".git", ".hidden", "foo.rs", "foo.tmp", "a", "", "foo.bar", "x", "keep",
    ]))
    .to_string();
    (text, name)
}

fn fuzz_ignore(total: usize, threads: usize, work_dir: &Path) -> usize {
    run_parallel("tree::Ignore", total, threads, |tid, start, end| {
        let mut rng = Rng::new(0x9999_0000_0000_0009u64 ^ (tid as u64).wrapping_mul(0x9e37));
        let mut kbuf = KBuf::new(32768, 131072, 32768);
        let root = thread_root(work_dir, "ignore", tid);
        for idx in start..end {
            let (text, name) = gen_gitignore(&mut rng);
            std::fs::write(root.join(".gitignore"), &text).unwrap();
            let (r_names, r_sufs, r_skip) = stock_tree::oracle_ignore(&root, &name);
            let raw = text.as_bytes().to_vec();
            let k_ig = kbuf.call_io(6, &json!(null), |req, _| match req {
                1 => (0, raw.clone()),
                _ => panic!("unexpected req {req}"),
            });
            let k_names: Vec<String> = serde_json::from_value(k_ig["names"].clone()).unwrap();
            let k_sufs: Vec<String> = serde_json::from_value(k_ig["suffixes"].clone()).unwrap();
            let k_skip = kbuf.call(7, &json!([k_ig, name])).as_bool().unwrap();
            if r_names != k_names || r_sufs != k_sufs || r_skip != k_skip {
                return Err(format!(
                    "idx={idx} text={text:?} name={name:?}\n  rust=({r_names:?}, {r_sufs:?}, {r_skip})\n  k   =({k_names:?}, {k_sufs:?}, {k_skip})"
                ));
            }
        }
        Ok(())
    })
}

/// A fresh scratch root per entry point and thread.
fn thread_root(work_dir: &Path, what: &str, tid: usize) -> PathBuf {
    let root = work_dir.join("fuzz-roots").join(format!("{what}-{tid}"));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    root
}

fn gen_manifest(rng: &mut Rng) -> Vec<u8> {
    let mut s = String::new();
    if rng.bool(9, 10) {
        s.push_str("[package]\n");
        if rng.bool(9, 10) {
            s.push_str(rng.pick(&["name = \"fpkg\"\n", "name = \"f-pkg\"\n", "name = 'lit'\n", "name = 5\n", "name = \"\"\n"]));
        }
        s.push_str(rng.pick(&["", "version = \"0.1.0\"\n", "edition.workspace = true\n", "autotests = false\n", "autobins = false\n", "autotests = \"no\"\n"]));
    }
    for _ in 0..rng.usize(3) {
        match rng.usize(5) {
            0 => s.push_str(rng.pick(&["[lib]\n", "[lib]\ntest = false\n", "[lib]\nharness = false\n", "[lib]\npath = \"src/other.rs\"\n", "lib = 3\n"])),
            1 => s.push_str(rng.pick(&["[[test]]\nname = \"it\"\n", "[[test]]\nname = \"it\"\nharness = false\n", "[[test]]\nname = \"it\"\ntest = false\n", "[[test]]\npath = \"tests/it.rs\"\n", "[[test]]\nname = \"it\"\npath = \"tests/it.rs\"\n"])),
            2 => s.push_str(rng.pick(&[
                "[[bin]]\nname = \"fpkg\"\n", "[[bin]]\nname = \"tool\"\npath = \"src/lib.rs\"\n", "[[bin]]\nname = \"b\"\n",
                // AUDIT.md finding 6: equal paths spelled differently, and
                // `bin` or `test` that is not an array of tables.
                "[[bin]]\nname = \"q\"\npath = \"./src/lib.rs\"\n", "[[bin]]\nname = \"q\"\npath = \"src//lib.rs\"\n",
                "[[bin]]\nname = \"q\"\npath = \"src/./lib.rs\"\n", "[[test]]\nname = \"q\"\npath = \"tests/./it.rs\"\n",
                "[bin.x]\nname = \"q\"\n", "bin = 3\n", "bin = [1, 'x']\n", "[test.y]\nname = \"it\"\n", "test = [[]]\n",
            ])),
            3 => s.push_str(rng.pick(&["[dependencies]\nserde = \"1\"\n", "[workspace]\n", "# comment\n", "\n", "[features]\ndefault = []\n"])),
            _ => {
                s.push_str("x = ");
                s.push_str(&gen_toml_val(rng, 1));
                s.push('\n');
            }
        }
    }
    let mut raw = s.into_bytes();
    if rng.bool(1, 2) {
        mutate_bytes(rng, &mut raw);
    }
    raw
}

fn gen_lib(rng: &mut Rng) -> String {
    let mut src = String::new();
    let n = 1 + rng.usize(4);
    for i in 0..n {
        if rng.bool(1, 2) {
            src.push_str(rng.pick(&["#[test]\n", "#[tokio::test]\n", "#[test]\n#[ignore]\n", "#[ignore = \"why\"]\n#[test]\n"]));
        }
        if rng.bool(1, 3) {
            src.push_str(rng.pick(&["pub ", "async ", "unsafe ", "pub async "]));
        }
        src.push_str(&format!("fn t_{i}() {{ {} }}\n", gen_rust_src(rng)));
        if rng.bool(1, 4) {
            src.push_str(&format!("mod m_{i} {{ #[test] fn inner_{i}() {{}} }}\n"));
        }
        if rng.bool(1, 6) {
            src.push_str(&format!("{}mod it;\n", gen_attr(rng)));
        }
    }
    src
}

/// An attribute body around `path`: the forms Rust's `path_attribute`
/// accepts and the near misses it refuses (AUDIT.md finding 6, T5).
fn gen_attr(rng: &mut Rng) -> String {
    let frags = [
        " ", "\t", "\u{a0}", "\u{2003}", "\n", "path", "path", "paths", "pat", "(", ")", "=", "==", "\"", "\"it.rs\"",
        "\"tests/it.rs\"", "\"../src/lib.rs\"", "'", "x", "bad", ",", "]", "[", "\\", "\"\"", "é", "test", "#",
    ];
    let mut a = String::new();
    for _ in 0..1 + rng.usize(7) {
        a.push_str(rng.pick(&frags));
    }
    format!("#[{a}]\n")
}

fn targets_json(rust: &Result<Vec<discover::Target>, String>) -> Value {
    match rust {
        Ok(ts) => json!(ts
            .iter()
            .map(|t| json!({
                "kind": match t.kind {
                    discover::Kind::Lib => "lib",
                    discover::Kind::Bin => "bin",
                    discover::Kind::Test => "test",
                },
                "name": t.name,
                "harness": t.harness,
                "tests": t.tests.iter().map(|x| json!({"name": x.name, "ignored": x.ignored})).collect::<Vec<_>>(),
            }))
            .collect::<Vec<_>>()),
        Err(e) => json!(e),
    }
}

/// `discover::targets` on a package written to disk: a generated (and half
/// the time byte-edited) manifest over a generated library and test file.
/// Rust reads the files itself; K reads them through the host shim.
fn fuzz_targets(total: usize, threads: usize, work_dir: &Path) -> usize {
    run_parallel("discover::targets", total, threads, |tid, start, end| {
        let mut rng = Rng::new(0xAAAA_0000_0000_000Au64 ^ (tid as u64).wrapping_mul(0x9e37));
        let mut kbuf = KBuf::new(65536, 262144, 65536);
        let dir = thread_root(work_dir, "targets", tid);
        std::fs::create_dir_all(dir.join("src")).unwrap();
        std::fs::create_dir_all(dir.join("tests")).unwrap();
        for idx in start..end {
            let manifest = gen_manifest(&mut rng);
            std::fs::write(dir.join("Cargo.toml"), &manifest).unwrap();
            if rng.bool(1, 8) {
                // Automatic targets: a directory with or without `main.rs`, a
                // directory named `*.rs`, a link, names that sort with a suffix.
                for sub in ["src/bin", "tests"] {
                    let _ = std::fs::remove_dir_all(dir.join(sub));
                    std::fs::create_dir_all(dir.join(sub)).unwrap();
                    for _ in 0..rng.usize(5) {
                        let name = *rng.pick(&["a.rs", "a-b.rs", "a.b.rs", "m.rs", "q.rs", "q-x.rs", "z.txt", ".rs", "é.rs"]);
                        match rng.usize(5) {
                            0 => { let _ = std::fs::create_dir_all(dir.join(sub).join(name.trim_end_matches(".rs")).join("x")); }
                            1 => { let d = dir.join(sub).join(name.trim_end_matches(".rs")); let _ = std::fs::create_dir_all(&d); let _ = std::fs::write(d.join("main.rs"), gen_lib(&mut rng)); }
                            2 => { let _ = std::fs::create_dir_all(dir.join(sub).join(name)); }
                            3 => { let _ = std::os::unix::fs::symlink("../src/lib.rs", dir.join(sub).join(name)); }
                            _ => { let _ = std::fs::write(dir.join(sub).join(name), gen_lib(&mut rng)); }
                        }
                    }
                }
                std::fs::write(dir.join("tests/it.rs"), gen_lib(&mut rng)).unwrap();
            }
            if idx % 16 == start % 16 || rng.bool(1, 8) {
                std::fs::write(dir.join("src/lib.rs"), gen_lib(&mut rng)).unwrap();
                std::fs::write(dir.join("tests/it.rs"), gen_lib(&mut rng)).unwrap();
            }
            let rust = targets_json(&discover::targets(&dir));
            let mut base = PathBuf::new();
            let kv = kbuf.call_io(12, &json!(dir), |req, name| {
                if req == 7 {
                    base = PathBuf::from(name);
                    (0, vec![])
                } else {
                    io_real(&base, req, name)
                }
            });
            if rust != kv {
                return Err(format!(
                    "idx={idx} manifest={:?}\n  rust={rust}\n  k   ={kv}",
                    String::from_utf8_lossy(&manifest)
                ));
            }
        }
        Ok(())
    })
}

/// `discover::path_attribute` (private) against K op 14.
fn fuzz_path_attribute(total: usize, threads: usize) -> usize {
    run_parallel("discover::path_attribute", total, threads, |tid, start, end| {
        let mut rng = Rng::new(0x5151_0000_0000_0014u64 ^ (tid as u64).wrapping_mul(0x9e37));
        let mut kbuf = KBuf::new(4096, 16384, 4096);
        for idx in start..end {
            let attrs: Vec<String> = (0..1 + rng.usize(3))
                .map(|_| {
                    let a = gen_attr(&mut rng);
                    a[2..a.len() - 2].to_string()
                })
                .collect();
            let rust = json!(stock_discover::oracle_path_attribute(&attrs));
            let k = kbuf.call(14, &json!(attrs));
            if rust != k {
                return Err(format!("idx={idx} attrs={attrs:?}\n  rust={rust}\n  k   ={k}"));
            }
        }
        Ok(())
    })
}

/// `checks::Workspace::read` (its private package map) against K op 15, on
/// a generated root manifest and members written to disk.
fn fuzz_workspace(total: usize, threads: usize, work_dir: &Path) -> usize {
    run_parallel("checks::Workspace::read", total, threads, |tid, start, end| {
        let mut rng = Rng::new(0x5151_0000_0000_0015u64 ^ (tid as u64).wrapping_mul(0x9e37));
        let mut kbuf = KBuf::new(65536, 262144, 65536);
        let root = thread_root(work_dir, "workspace", tid);
        for d in ["p", "q", "r/s"] {
            std::fs::create_dir_all(root.join(d)).unwrap();
        }
        for idx in start..end {
            let members: Vec<String> = (0..rng.usize(4))
                .map(|_| rng.pick(&["'p'", "'./p'", "'p/'", "'p//'", "'q'", "'r/s'", "'r/./s'", "'missing'", "1", "true", "{a=1}", "''", "'.'"]).to_string())
                .collect();
            let mut text = match rng.usize(8) {
                0 => String::new(),
                1 => "[workspace]\n".to_string(),
                2 => "[workspace]\nmembers = 'p'\n".to_string(),
                _ => format!("[workspace]\nmembers = [{}]\n", members.join(", ")),
            };
            if rng.bool(1, 4) {
                text.push_str(&format!("x = {}\n", gen_toml_val(&mut rng, 1)));
            }
            let mut raw = text.into_bytes();
            if rng.bool(1, 4) {
                mutate_bytes(&mut rng, &mut raw);
            }
            std::fs::write(root.join("Cargo.toml"), &raw).unwrap();
            if idx % 8 == start % 8 || rng.bool(1, 4) {
                for d in ["p", "q", "r/s"] {
                    let mut m = gen_manifest(&mut rng);
                    if rng.bool(1, 3) {
                        m = format!("[package]\nname = {}\n", rng.pick(&["'p'", "'q'", "'s'", "'p'", "5", "''"])).into_bytes();
                    }
                    std::fs::write(root.join(d).join("Cargo.toml"), m).unwrap();
                }
            }
            let rust = match stock_checks::oracle_packages(&root) {
                Ok(list) => Value::Object(list.into_iter().map(|(k, v)| (k, json!(v.to_string_lossy()))).collect()),
                Err(e) => json!(e),
            };
            let mut base = PathBuf::new();
            let k = kbuf.call_io(15, &json!(root), |req, name| {
                if req == 7 {
                    base = PathBuf::from(name);
                    (0, vec![])
                } else {
                    io_real(&base, req, name)
                }
            });
            if rust != k {
                return Err(format!("idx={idx} root={:?}\n  rust={rust}\n  k   ={k}", String::from_utf8_lossy(&raw)));
            }
        }
        Ok(())
    })
}

fn gen_text(rng: &mut Rng) -> String {
    let mut s = String::new();
    for _ in 0..rng.usize(4) {
        s.push_str(rng.pick(&["x", "src/lib.rs", "LLP 1000", " ", "\n", "\r", "`", "é", "\u{2028}", "a b", "\"", "\\", "-", "#", "0001", "·"]));
    }
    s
}

fn gen_json_value(rng: &mut Rng, depth: usize) -> Value {
    match rng.usize(if depth > 3 { 6 } else { 8 }) {
        0 => json!(null),
        1 => json!(rng.bool(1, 2)),
        2 => json!(*rng.pick(&[0i64, -1, 1, 42, i64::MIN, i64::MAX])),
        3 => json!(*rng.pick(&[u64::MAX, 4294967296u64, 9223372036854775808u64])),
        4 => json!(*rng.pick(&[1.5f64, -0.0, 1e300, 5e-324, -2.5, 0.1, 1e21, 1e-7])),
        5 => json!(gen_text(rng)),
        6 => Value::Array((0..rng.usize(3)).map(|_| gen_json_value(rng, depth + 1)).collect()),
        _ => Value::Object((0..rng.usize(3)).map(|_| (gen_text(rng), gen_json_value(rng, depth + 1))).collect()),
    }
}

fn answer_value(a: &exact_governs::answer::Answer) -> Value {
    let mut v = serde_json::to_value(a).unwrap();
    let unknown: Vec<_> = a.unknown.iter().map(|u| json!({"number": u.number, "sites": u.sites})).collect();
    let malformed: Vec<_> = a.malformed.iter().map(|m| json!({"file": m.file, "message": m.message})).collect();
    v["unknown"] = json!(unknown);
    v["malformed"] = json!(malformed);
    v
}

/// `cli::render` against K op 19 on generated answers: owner entries of any
/// JSON, counts past u32, decisions with equal sites (AUDIT.md finding 3).
fn fuzz_render(total: usize, threads: usize) -> usize {
    use exact_governs::answer::{Answer, Check, Decision, Governing, PropertyAnswer, Scope, Unknown};
    run_parallel("cli::render", total, threads, |tid, start, end| {
        let mut rng = Rng::new(0x5151_0000_0000_0019u64 ^ (tid as u64).wrapping_mul(0x9e37));
        let mut kbuf = KBuf::new(65536, 262144, 65536);
        let words: [&'static str; 8] = ["full", "stub", "file", "absent", "directory", "holds", "fails", "unmeasured"];
        let count = |rng: &mut Rng| -> usize {
            *rng.pick(&[0usize, 1, 2, 3, 7, 4294967295, 4294967296, usize::MAX, 9223372036854775808])
        };
        for idx in start..end {
            let numbers = ["0001", "0002", "1000", "0010", "9999"];
            let a = Answer {
                path: gen_text(&mut rng),
                kind: *rng.pick(&["file", "directory", "absent"]),
                files_read: count(&mut rng),
                files_from: if rng.bool(1, 2) { tree::Source::Git } else { tree::Source::Walk },
                documents: (0..rng.usize(3))
                    .map(|_| Governing {
                        number: rng.pick(&numbers).to_string(),
                        title: gen_text(&mut rng),
                        file: gen_text(&mut rng),
                        status: *rng.pick(&words),
                        stated: gen_text(&mut rng),
                        scope: if rng.bool(1, 2) { Scope::Path } else { Scope::Within },
                        patterns: (0..rng.usize(3)).map(|_| gen_text(&mut rng)).collect(),
                        supersedes: (0..rng.usize(2)).map(|_| rng.pick(&numbers).to_string()).collect(),
                        superseded_by: (0..rng.usize(2)).map(|_| rng.pick(&numbers).to_string()).collect(),
                        properties: (0..rng.usize(3))
                            .map(|_| PropertyAnswer {
                                id: gen_text(&mut rng),
                                statement: gen_text(&mut rng),
                                check: if rng.bool(1, 2) { Some(gen_text(&mut rng)) } else { None },
                                status: *rng.pick(&words[5..]),
                            })
                            .collect(),
                    })
                    .collect(),
                decisions: (0..rng.usize(5))
                    .map(|_| Decision {
                        number: rng.pick(&numbers).to_string(),
                        title: gen_text(&mut rng),
                        status: *rng.pick(&words),
                        sites: count(&mut rng),
                        sections: (0..rng.usize(3)).map(|_| gen_text(&mut rng)).collect(),
                    })
                    .collect(),
                checks: (0..rng.usize(3))
                    .map(|_| Check {
                        command: gen_text(&mut rng),
                        gate: *rng.pick(&[None, Some(true), Some(false)]),
                        judges: (0..rng.usize(3)).map(|_| gen_text(&mut rng)).collect(),
                    })
                    .collect(),
                owner: match rng.usize(4) {
                    0 => json!({"map": "absent"}),
                    1 => json!({"map": "owners.toml", "entry": null}),
                    2 => json!({"map": "malformed", "error": {"file": "owners.toml", "message": gen_text(&mut rng)}}),
                    _ => json!({"map": "owners.toml", "entry": gen_json_value(&mut rng, 0)}),
                },
                unknown: (0..rng.usize(3))
                    .map(|_| Unknown {
                        number: rng.pick(&numbers).to_string(),
                        sites: (0..1 + rng.usize(2))
                            .map(|_| exact_diag::Range { file: gen_text(&mut rng), start: count(&mut rng) % 1000, end: count(&mut rng) % 1000, line: 1 + rng.usize(9), column: 1 + rng.usize(9) })
                            .collect(),
                    })
                    .collect(),
                malformed: (0..rng.usize(2))
                    .map(|_| exact_governs::copied::Malformed { file: gen_text(&mut rng), message: gen_text(&mut rng) })
                    .collect(),
            };
            let asked = gen_text(&mut rng);
            let rust = json!(exact_governs::cli::render(&a, &asked));
            let k = kbuf.call(19, &json!([answer_value(&a), asked]));
            if rust != k {
                return Err(format!("idx={idx} answer={}\n  rust={rust}\n  k   ={k}", answer_value(&a)));
            }
        }
        Ok(())
    })
}

/// `cli::run` (the `exact governs` handler) against K op 20 on a generated
/// tree on disk: a record, sources, an ownership map and a copy record, asked
/// from rotating directories about rotating targets. Result, text and
/// findings are compared.
fn fuzz_run(total: usize, threads: usize, work_dir: &Path) -> usize {
    run_parallel("cli::run", total, threads, |tid, start, end| {
        let mut rng = Rng::new(0x5151_0000_0000_0020u64 ^ (tid as u64).wrapping_mul(0x9e37));
        let mut kbuf = KBuf::new(65536, 262144, 65536);
        let root = thread_root(work_dir, "run", tid);
        for d in ["llp", "src/a", "copied", "empty"] {
            std::fs::create_dir_all(root.join(d)).unwrap();
        }
        std::fs::write(root.join("src/a/b.rs"), "// LLP 1000\n").unwrap();
        for idx in start..end {
            if idx % 32 == start % 32 || rng.bool(1, 8) {
                for i in 0..3 {
                    let (name, text) = gen_md_doc(&mut rng);
                    let _ = name;
                    std::fs::write(root.join(format!("llp/100{i}-d.rfc.md")), text).unwrap();
                }
                let mut lib = gen_cite_input(&mut rng, idx).into_bytes();
                if rng.bool(1, 16) {
                    lib.push(0xff);
                }
                std::fs::write(root.join("src/lib.rs"), lib).unwrap();
                let mut owners = gen_owners_toml(&mut rng);
                if rng.bool(1, 4) {
                    mutate_bytes(&mut rng, &mut owners);
                }
                std::fs::write(root.join("owners.toml"), owners).unwrap();
                std::fs::write(root.join("copied/a.toml"), gen_copied_toml(&mut rng)).unwrap();
            }
            let cwd = root.join(rng.pick(&["", "src", "src/a", "llp", "missing", "empty"]));
            let target = rng.pick(&[None, Some("."), Some("src"), Some("src/"), Some("src/lib.rs"), Some("src/a/b.rs"), Some("../x"), Some("llp"), Some("missing"), Some("a b"), Some("é"), Some("src//a/./b.rs"), Some("")]).map(str::to_string);
            let request = exact_op::Request {
                verb: "governs",
                host: None,
                target: target.clone(),
                flags: Default::default(),
                args: Default::default(),
                argv: vec![],
                cwd: cwd.clone(),
            };
            let out = exact_governs::cli::run(&request);
            let rust = json!({"result": out.result, "text": out.text, "findings": serde_json::to_value(&out.findings).unwrap()});
            let mut base = PathBuf::new();
            let mut k = kbuf.call_io(20, &json!([cwd, target]), |req, name| {
                if req == 7 {
                    base = PathBuf::from(name);
                    (0, vec![])
                } else {
                    io_real(&base, req, name)
                }
            });
            let k = json!({"result": k["result"].take(), "text": k["text"].take(), "findings": k["findings"].take()});
            if rust != k {
                return Err(format!("idx={idx} cwd={cwd:?} target={target:?}\n  rust={rust}\n  k   ={k}"));
            }
        }
        Ok(())
    })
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
