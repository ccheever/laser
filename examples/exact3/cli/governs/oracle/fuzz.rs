use exact_governs::checks::Workspace;
use exact_governs::cite;
use exact_governs::copied::Copy as GvCopy;
use exact_governs::discover;
use exact_governs::record::{self, Pattern, Record};
use exact_governs::tree;
use serde::Deserialize;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::Instant;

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
                return serde_json::from_slice(data).unwrap_or_else(|e| {
                    panic!(
                        "bad K JSON on cmd {command}: {e} for {:?}",
                        String::from_utf8_lossy(data)
                    )
                });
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
    eprintln!("PASS [{name}]: {total} inputs in {ms} ms");
    total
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
    json!({"documents": docs, "problems": probs})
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
                        json!([kind, e.file_name().to_string_lossy()])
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

#[derive(Clone, Debug, Deserialize)]
struct StockCopy {
    path: String,
    from: String,
    oracle: String,
    check: String,
    gate: bool,
}

#[derive(Deserialize)]
struct StockCopyFile {
    #[serde(default)]
    copy: Vec<StockCopy>,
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
        7 => (*rng.pick(&["0", "42", "-7", "+5", "1_000", "0x1f", "0o77", "0b1010"])).into(),
        8 => (*rng.pick(&["3.14", "-0.5", "1e10", "1.5e-2", "inf", "nan"])).into(),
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
        _ => (*rng.pick(&["\"unclosed", "tru", "[1, 2", "{a = 1", "= 1", ""])).into(),
    }
}

fn gen_copied_toml(rng: &mut Rng) -> Vec<u8> {
    if rng.bool(1, 20) {
        return vec![b'[', b'[', b'c', b'o', b'p', b'y', b']', b']', b'\n', 0xff, 0xfe];
    }
    let mut s = String::new();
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
            let key = *rng.pick(&["path", "paths", "owner", "note", "a.b", "'k'", "\"k2\""]);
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

fn stock_owner_mem(bytes: &[u8], path: &str) -> Value {
    let text = match std::str::from_utf8(bytes) {
        Ok(t) => t,
        Err(e) => {
            return json!({
                "map": "malformed",
                "error": {
                    "file": "owners.toml",
                    "message": format!("the ownership map is not UTF-8: byte {} is not valid", e.valid_up_to())
                }
            });
        }
    };
    let value: toml::Value = match toml::from_str(text) {
        Ok(v) => v,
        Err(e) => {
            return json!({
                "map": "malformed",
                "error": {
                    "file": "owners.toml",
                    "message": format!("the ownership map does not parse: {}", e.message())
                }
            });
        }
    };
    let mut best: Option<(usize, &toml::Table)> = None;
    let mut stack = vec![&value];
    while let Some(node) = stack.pop() {
        match node {
            toml::Value::Table(table) => {
                let single = table
                    .get("path")
                    .and_then(toml::Value::as_str)
                    .into_iter();
                let many = table
                    .get("paths")
                    .and_then(toml::Value::as_array)
                    .into_iter()
                    .flatten()
                    .filter_map(toml::Value::as_str);
                for pat in single.chain(many) {
                    if (Pattern { text: pat.into(), line: 1 }).contains(path)
                        && best.map_or(true, |(len, _)| pat.len() > len)
                    {
                        best = Some((pat.len(), table));
                    }
                }
                stack.extend(table.values());
            }
            toml::Value::Array(items) => stack.extend(items),
            _ => {}
        }
    }
    let entry = best.map(|(_, t)| serde_json::to_value(t).unwrap());
    json!({"map": "owners.toml", "entry": entry})
}

fn stock_copies_mem(bytes: &[u8]) -> (bool, Vec<Value>) {
    let text = match std::str::from_utf8(bytes) {
        Ok(t) => t,
        Err(_) => return (false, vec![]),
    };
    match toml::from_str::<StockCopyFile>(text) {
        Ok(parsed) => (
            true,
            parsed
                .copy
                .into_iter()
                .map(|c| {
                    json!({
                        "path": c.path,
                        "from": c.from,
                        "oracle": c.oracle,
                        "check": c.check,
                        "gate": c.gate,
                        "file": "copied/a.toml",
                    })
                })
                .collect(),
        ),
        Err(_) => (false, vec![]),
    }
}

fn fuzz_toml(total: usize, threads: usize) -> usize {
    run_parallel("copied TOML (read_copies+owner)", total, threads, |tid, start, end| {
        let mut rng = Rng::new(0x7777_0000_0000_0007u64 ^ (tid as u64).wrapping_mul(0x9e37));
        let mut kbuf = KBuf::new(65536, 262144, 65536);
        let dir_json = serde_json::to_vec(&json!([[1, "a.toml"]])).unwrap();
        for idx in start..end {
            if (idx & 1) == 0 {
                let raw = gen_copied_toml(&mut rng);
                let (r_ok, r_copies) = stock_copies_mem(&raw);
                let kv = kbuf.call_io(9, &json!(null), |req, _| match req {
                    2 => (0, dir_json.clone()),
                    1 => (0, raw.clone()),
                    _ => panic!("unexpected req {req}"),
                });
                let k_copies = kv[0].as_array().unwrap();
                let k_errs = kv[1].as_array().unwrap();
                let k_ok = k_errs.is_empty();
                if r_ok != k_ok || (r_ok && *k_copies != r_copies) {
                    return Err(format!(
                        "copies idx={idx} input={:?}\n  rust_ok={r_ok} rust={r_copies:?}\n  k_ok={k_ok} k={kv}",
                        String::from_utf8_lossy(&raw)
                    ));
                }
            } else {
                let raw = gen_owners_toml(&mut rng);
                let path = *rng.pick(&["src/lib.rs", "src/a/b.rs", "cli/main.rs", "other.rs", ""]);
                let r = stock_owner_mem(&raw, path);
                let k = kbuf.call_io(10, &json!(path), |req, _| match req {
                    1 => (0, raw.clone()),
                    _ => panic!("unexpected req {req}"),
                });
                let r_map = r["map"].as_str().unwrap();
                let k_map = k["map"].as_str().unwrap();
                if r_map != k_map || (r_map == "owners.toml" && r["entry"] != k["entry"]) {
                    return Err(format!(
                        "owner idx={idx} path={path:?} input={:?}\n  rust={r}\n  k   ={k}",
                        String::from_utf8_lossy(&raw)
                    ));
                }
            }
        }
        Ok(())
    })
}

fn stock_lex_codes(text: &str) -> Vec<u32> {
    let s: Vec<char> = text.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < s.len() {
        let c = s[i];
        let next = s.get(i + 1).copied();
        if c.is_whitespace() {
            i += 1;
        } else if c == '/' && next == Some('/') {
            while i < s.len() && s[i] != '\n' {
                i += 1;
            }
        } else if c == '/' && next == Some('*') {
            let mut depth = 0usize;
            while i < s.len() {
                if s[i] == '/' && s.get(i + 1) == Some(&'*') {
                    depth += 1;
                    i += 2;
                } else if s[i] == '*' && s.get(i + 1) == Some(&'/') {
                    depth -= 1;
                    i += 2;
                    if depth == 0 {
                        break;
                    }
                } else {
                    i += 1;
                }
            }
        } else if c == '"' {
            i += 1;
            while i < s.len() {
                if s[i] == '\\' {
                    i += 2;
                } else if s[i] == '"' {
                    i += 1;
                    break;
                } else {
                    i += 1;
                }
            }
        } else if c == '\'' {
            if s.get(i + 1) == Some(&'\\') {
                let mut j = i + 3;
                while j < s.len() && s[j] != '\'' {
                    j += 1;
                }
                i = j + 1;
            } else if s.get(i + 2) == Some(&'\'') {
                i += 3;
            } else {
                i += 1;
            }
        } else if c == '#'
            && (next == Some('[') || (next == Some('!') && s.get(i + 2) == Some(&'[')))
        {
            let open = if next == Some('[') { i + 1 } else { i + 2 };
            let mut depth = 0usize;
            let mut j = open;
            while j < s.len() {
                match s[j] {
                    '"' => {
                        j += 1;
                        while j < s.len() {
                            if s[j] == '\\' {
                                j += 2;
                            } else if s[j] == '"' {
                                j += 1;
                                break;
                            } else {
                                j += 1;
                            }
                        }
                        continue;
                    }
                    '[' => {
                        depth += 1;
                    }
                    ']' => {
                        depth -= 1;
                        if depth == 0 {
                            j += 1;
                            break;
                        }
                    }
                    _ => {}
                }
                j += 1;
            }
            i = j;
            if next == Some('[') {
                out.push(2);
            }
        } else if c.is_alphabetic() || c == '_' {
            let start = i;
            while i < s.len() && (s[i].is_alphanumeric() || s[i] == '_') {
                i += 1;
            }
            let word: String = s[start..i].iter().collect();
            let raw_prefix = matches!(word.as_str(), "r" | "br" | "cr");
            if raw_prefix && (s.get(i) == Some(&'"') || s.get(i) == Some(&'#')) {
                let mut hashes = 0;
                let mut j = i;
                while s.get(j) == Some(&'#') {
                    hashes += 1;
                    j += 1;
                }
                if s.get(j) == Some(&'"') {
                    i = j + 1;
                    while i < s.len() {
                        if s[i] == '"' && (1..=hashes).all(|k| s.get(i + k) == Some(&'#')) {
                            i += 1 + hashes;
                            break;
                        }
                        i += 1;
                    }
                    continue;
                }
                if word == "r"
                    && hashes == 1
                    && s.get(j).is_some_and(|c| c.is_alphabetic() || *c == '_')
                {
                    i = j;
                    while i < s.len() && (s[i].is_alphanumeric() || s[i] == '_') {
                        i += 1;
                    }
                    out.push(1);
                    continue;
                }
            }
            if matches!(word.as_str(), "b" | "c") && s.get(i) == Some(&'"') {
                i += 1;
                while i < s.len() {
                    if s[i] == '\\' {
                        i += 2;
                    } else if s[i] == '"' {
                        i += 1;
                        break;
                    } else {
                        i += 1;
                    }
                }
                continue;
            }
            if word == "b" && s.get(i) == Some(&'\'') {
                if s.get(i + 1) == Some(&'\\') {
                    let mut j = i + 3;
                    while j < s.len() && s[j] != '\'' {
                        j += 1;
                    }
                    i = j + 1;
                } else if s.get(i + 2) == Some(&'\'') {
                    i += 3;
                } else {
                    i += 1;
                }
                continue;
            }
            out.push(1);
        } else if c.is_ascii_digit() {
            while i < s.len() && (s[i].is_alphanumeric() || s[i] == '_') {
                i += 1;
            }
        } else {
            match c {
                '{' => out.push(3),
                '}' => out.push(4),
                ';' => out.push(5),
                ':' | '<' | '>' | '(' | ')' | ',' | '!' | '-' | '&' | '*' | '.' => {}
                _ => out.push(6),
            }
            i += 1;
        }
    }
    out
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
            let r = stock_lex_codes(&src);
            let kv = kbuf.call(13, &json!(src));
            let k: Vec<u32> = serde_json::from_value(kv).unwrap();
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

fn stock_ignore(text: &str, name: &str) -> (Vec<String>, Vec<String>, bool) {
    let mut names = Vec::new();
    let mut suffixes = Vec::new();
    for line in text.lines().map(str::trim) {
        let item = line.strip_suffix('/').unwrap_or(line);
        if let Some(suffix) = item.strip_prefix('*') {
            if !suffix.contains(['*', '/', '?', '[']) {
                suffixes.push(suffix.to_string());
            }
        } else if !item.is_empty() && !item.contains(['*', '/', '?', '[', '!', '#']) {
            names.push(item.to_string());
        }
    }
    let skips = name.starts_with('.')
        || names.iter().any(|n| n == name)
        || suffixes.iter().any(|s| name.ends_with(s.as_str()));
    (names, suffixes, skips)
}

fn fuzz_ignore(total: usize, threads: usize) -> usize {
    run_parallel("tree::Ignore", total, threads, |tid, start, end| {
        let mut rng = Rng::new(0x9999_0000_0000_0009u64 ^ (tid as u64).wrapping_mul(0x9e37));
        let mut kbuf = KBuf::new(32768, 131072, 32768);
        for idx in start..end {
            let (text, name) = gen_gitignore(&mut rng);
            let (r_names, r_sufs, r_skip) = stock_ignore(&text, &name);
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

fn fuzz_disk_targets(total: usize, work_dir: &Path) -> usize {
    let t0 = Instant::now();
    let dir = work_dir.join("fuzz-disc");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("src")).unwrap();
    std::fs::write(
        dir.join("Cargo.toml"),
        "[package]\nname = \"fpkg\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    )
    .unwrap();
    let mut rng = Rng::new(0xAAAA_0000_0000_000Au64);
    let mut kbuf = KBuf::new(65536, 262144, 65536);
    for idx in 0..total {
        let mut src = String::new();
        let n = 1 + rng.usize(4);
        for i in 0..n {
            if rng.bool(1, 2) {
                src.push_str(rng.pick(&["#[test]\n", "#[tokio::test]\n", "#[test]\n#[ignore]\n", "#[ignore = \"why\"]\n#[test]\n"]));
            }
            if rng.bool(1, 3) {
                src.push_str(rng.pick(&["pub ", "async ", "unsafe ", "pub async "]));
            }
            src.push_str(&format!("fn t_{i}() {{ {} }}\n", gen_rust_src(&mut rng)));
            if rng.bool(1, 4) {
                src.push_str(&format!("mod m_{i} {{ #[test] fn inner_{i}() {{}} }}\n"));
            }
        }
        std::fs::write(dir.join("src/lib.rs"), &src).unwrap();
        let rust = discover::targets(&dir);
        let mut base = PathBuf::new();
        let kv = kbuf.call_io(12, &json!(dir), |req, name| {
            if req == 7 {
                base = PathBuf::from(name);
                (0, vec![])
            } else {
                io_real(&base, req, name)
            }
        });
        let r_json = match &rust {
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
        };
        if r_json != kv {
            eprintln!("FAIL [discover::targets]: idx={idx} src={src:?}\n  rust={r_json}\n  k   ={kv}");
            std::process::exit(1);
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
    eprintln!("PASS [discover::targets disk]: {total} packages in {} ms", t0.elapsed().as_millis());
    total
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
    if want("toml") {
        report.insert("copied_toml", fuzz_toml(count, threads));
    }
    if want("discover_lex") {
        report.insert("discover_lex", fuzz_discover_lex(count, threads));
    }
    if want("ignore") {
        report.insert("tree_ignore", fuzz_ignore(count, threads));
    }
    if want("discover_disk") {
        let disk_n = (count / 1000).max(500).min(2000);
        report.insert("discover_targets_disk", fuzz_disk_targets(disk_n, &work_dir));
    }
    println!("{}", serde_json::to_string(&report).unwrap());
}
