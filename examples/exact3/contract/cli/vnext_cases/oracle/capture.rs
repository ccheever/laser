// Observe each call once. Return the original result to the test, including
// errors, so a failed assertion stops that test at exactly the stock point.
use contract::{CheckReport, CompileError, SourceMap};
use exact_plan::Plan;
use serde_json::{Value, json};
use std::{fs, io::Write, path::Path};

pub fn write(row: Value) {
    let mut dst = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(std::env::var_os("CAPTURE").unwrap())
        .unwrap();
    writeln!(dst, "{row}").unwrap();
}

pub fn record(op: &str, src: &str, answer: Value) {
    let raw: Vec<u32> = contract_syntax::lex_raw::scan_raw(src)
        .iter()
        .flat_map(|t| [t.kind as u32, t.start, t.end, t.line, t.col])
        .collect();
    write(json!({"test": std::thread::current().name(), "op":op,
                 "src":src, "raw":raw, "answer":answer}));
}

fn errors(es: &[CompileError]) -> Value {
    Value::Array(
        es.iter()
            .map(|e| serde_json::from_str(&e.to_json()).unwrap())
            .collect(),
    )
}

fn result(r: &Result<Plan, CompileError>) -> Value {
    match r {
        Ok(plan) => json!({"plan": plan.encode()}),
        Err(e) => json!({"errors": errors(std::slice::from_ref(e))}),
    }
}

pub fn compile(src: &str) -> Result<Plan, CompileError> {
    let r = contract::compile(src);
    let mut answer = result(&r);
    answer["parse_ok"] = json!(contract_syntax::parse(src).is_ok());
    record("compile", src, answer);
    r
}

pub fn compile_warned(src: &str) -> (Result<Plan, CompileError>, Vec<CompileError>) {
    let r = contract::compile_warned(src);
    let mut ans = result(&r.0);
    ans["warnings"] = errors(&r.1);
    record("compile_warned", src, ans);
    r
}

fn read(path: &Path) -> String {
    fs::read_to_string(path).unwrap()
}

pub fn compile_path(path: &Path) -> Result<Plan, CompileError> {
    if path.starts_with(std::env::temp_dir()) {
        for name in ["parts.contract", "styles.contract", "child.contract"] {
            let companion = path.with_file_name(name);
            if companion.exists() {
                record("companion", &read(&companion), json!({"path":companion}));
            }
        }
    }
    let r = contract::compile_path(path);
    let mut ans = result(&r);
    ans["path"] = json!(path);
    record("compile_path", &read(path), ans);
    r
}

pub fn compile_path_source_all(
    path: &Path,
    src: &str,
    mapped: bool,
) -> Result<(Plan, Option<SourceMap>), Vec<CompileError>> {
    let r = contract::compile_path_source_all(path, src, mapped);
    let mut ans = match &r {
        Ok((p, _)) => json!({"plan":p.encode()}),
        Err(es) => json!({"errors":errors(es)}),
    };
    ans["path"] = json!(path);
    ans["mapped"] = json!(mapped);
    record("compile_path_source_all", src, ans);
    r
}

pub fn check_path(path: &Path) -> CheckReport {
    let r = contract::check_path(path);
    record("check_path", &read(path), r.to_json_value());
    r
}

pub fn check_path_source(path: &Path, src: &str) -> CheckReport {
    let r = contract::check_path_source(path, src);
    record("check_path_source", src, r.to_json_value());
    r
}

pub fn check_and_fix_path(path: &Path) -> Result<(CheckReport, usize), String> {
    let src = read(path);
    let sibling = path.with_file_name("parts.contract");
    if sibling.exists() {
        record("companion", &read(&sibling), json!({"path":sibling}));
    }
    let before = contract::check_path(path).to_json_value();
    let r = contract::check_and_fix_path(path);
    let answer = match &r {
        Ok((report, n)) => json!({"report":report.to_json_value(), "applied":n}),
        Err(err) => json!({"error":err}),
    };
    // Independently collect per-pass requests, including a second check
    // against the new revision. Restore exactly what the stock call wrote.
    let finished = read(path);
    assert!(path.starts_with(std::env::temp_dir()));
    fs::write(path, &src).unwrap();
    for _ in 0..2 {
        let report = contract::check_path(path);
        if report.ok {
            break;
        }
        let current = read(path);
        let count = contract::edits::apply_machine_fixes(&report).unwrap();
        record(
            "machine_pass",
            &current,
            json!({"before":report.to_json_value(),
            "revision":contract::edits::sha256_revision(&current),"applied":count,"after":read(path)}),
        );
        if count == 0 {
            break;
        }
    }
    assert_eq!(read(path), finished);
    record(
        "check_and_fix_path",
        &src,
        json!({"before":before, "after":read(path), "result":answer}),
    );
    r
}

pub fn why_path_json(path: &Path, query: &str, stdin: Option<&str>) -> Value {
    let r = contract::why_path_json(path, query, stdin);
    record(
        "why_path_json",
        stdin.unwrap_or(&read(path)),
        json!({"path":path, "query":query,"stdin":stdin.is_some(),"report":r}),
    );
    r
}

pub fn verify_previews_path_json(
    path: &Path,
    filter: Option<&str>,
    stdin: Option<&str>,
) -> Result<Value, Vec<CompileError>> {
    let r = contract::verify_previews_path_json(path, filter, stdin);
    let report = match &r {
        Ok(value) => value.clone(),
        Err(es) => errors(es),
    };
    record(
        "verify_previews_path_json",
        stdin.unwrap_or(&read(path)),
        json!({"path":path,"filter":filter,"stdin":stdin.is_some(),"report":report}),
    );
    r
}

pub fn parse_cst(src: &str) -> contract_syntax::CstNode {
    let tree = contract_syntax::parse_cst(src);
    use contract_syntax::{CstChild, CstNode};
    fn visit(
        node: &CstNode,
        events: &mut Vec<u32>,
        hit: Option<&CstNode>,
        ids: &mut (u32, u32),
        src: &str,
    ) {
        if hit.is_some_and(|n| std::ptr::eq(n, node)) {
            ids.1 = ids.0;
        }
        ids.0 += 1;
        events.extend([
            0,
            node.kind as u32,
            u32::try_from(node.start).expect("CST byte offset exceeds u32"),
            0,
            u32::try_from(node.end).expect("CST byte offset exceeds u32"),
            0,
        ]);
        for child in &node.children {
            match child {
                CstChild::Node(n) => visit(n, events, hit, ids, src),
                CstChild::Token(t) => {
                    assert_eq!(t.text, &src[t.start..t.end]);
                    events.extend([
                        1,
                        t.kind as u32,
                        u32::try_from(t.start).expect("CST byte offset exceeds u32"),
                        0,
                        u32::try_from(t.end).expect("CST byte offset exceeds u32"),
                        0,
                    ]);
                }
            }
        }
        events.extend([2, 0, 0, 0, 0, 0]);
    }
    let offset = src.len() / 2;
    let mut events = Vec::new();
    let mut ids = (0, u32::MAX);
    visit(&tree, &mut events, tree.node_at(offset), &mut ids, src);
    record(
        "parse_cst",
        src,
        json!({"text":tree.text(),"events":events,"nodes":tree.node_count(),
        "leaves":tree.token_count(),"balanced":tree.is_balanced(),"offset":offset,"hit":ids.1}),
    );
    tree
}

pub fn parse(src: &str) -> Result<contract_syntax::File, contract_syntax::SyntaxError> {
    let r = contract_syntax::parse(src);
    record("parse", src, json!({"ok":r.is_ok()}));
    r
}

pub fn geometry(a: &str, b: &str, c: &str) -> contract_syntax::EditGeometryReport {
    let r = contract_syntax::measure_edit_geometry(a, b, c);
    record(
        "geometry",
        a,
        json!({"wrapped":b,"slipped":c,"report":format!("{r:?}")}),
    );
    record("wrapped", b, Value::Null);
    record("slipped", c, Value::Null);
    r
}

pub fn format_canonical(src: &str) -> Result<String, contract_syntax::SyntaxError> {
    let r = contract_syntax::fmt::format_canonical(src);
    record("canonical", src, json!({"output":r.as_ref().ok()}));
    r
}
