// LLP documents: `Record::parse` on generated markdown.
use super::*;

pub(crate) fn gen_md_doc(rng: &mut Rng) -> (String, String) {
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

pub(crate) fn record_to_json(rec: &Record) -> Value {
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

pub(crate) fn fuzz_record(total: usize, threads: usize) -> usize {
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
