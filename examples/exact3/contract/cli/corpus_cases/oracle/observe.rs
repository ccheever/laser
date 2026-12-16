// This harness is compiled against the stock CLI. Each original case runs
// in its own process. An abort still leaves every completed call on disk.
mod cases;
include!("vector.rs");

fn hex(text: &str) -> String {
    text.as_bytes().iter().map(|b| format!("{b:02x}")).collect()
}
fn case(name: &str) {
    println!("case\t{name}");
}
fn observe(kind: u8, source: &str, bytes: &[u8], id: &str) {
    let mut blob = Vec::new();
    let (raw, tokens, errors) = record(source, Span::at(1, 1, 1, 0), &mut blob);
    let mut out = std::fs::OpenOptions::new()
        .append(true)
        .create(true)
        .open("calls.bin")
        .unwrap();
    out.write_all(&blob).unwrap();
    let mut plans = std::fs::OpenOptions::new()
        .append(true)
        .create(true)
        .open("answers.bin")
        .unwrap();
    for x in [kind as u32, bytes.len() as u32, id.len() as u32] {
        plans.write_all(&x.to_le_bytes()).unwrap();
    }
    plans.write_all(bytes).unwrap();
    plans.write_all(id.as_bytes()).unwrap();
    println!(
        "call\t{kind}\t{}\t{raw}\t{tokens}\t{errors}\t{}\t{}\t{id}",
        source.len(),
        blob.len(),
        bytes.len()
    );
}
mod entry {
    use super::*;
    use contract::{CompileError, CompiledCollection};
    use exact_plan::Plan;
    include!("additional.rs");
    pub fn format_slate(s: &str) -> Result<String, contract_syntax::SyntaxError> {
        let r = contract_syntax::fmt_slate::format_slate(s);
        match &r {
            Ok(p) => observe(3, s, p.as_bytes(), ""),
            Err(e) => observe(3, s, &[], &e.id),
        }
        r
    }
    pub fn parse(s: &str) -> Result<contract_syntax::File, contract_syntax::SyntaxError> {
        let r = contract_syntax::parse(s);
        observe(4, s, &[], r.as_ref().err().map_or("", |e| e.id));
        r
    }
    pub fn parse_source_partial_raw(
        s: &str,
        source_id: u32,
    ) -> Result<contract_syntax::File, contract_syntax::Partial> {
        let r = contract_syntax::parse_source_partial_raw(s, source_id);
        observe(5, s, &[], r.as_ref().err().map_or("", |e| e.errors[0].id));
        r
    }
    pub fn snapshot(s: &str, w: &contract::Widget) -> Result<Plan, Vec<CompileError>> {
        println!(
            "widget\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            w.kind,
            w.component,
            w.props,
            w.refresh,
            w.families.join(","),
            w.requires_secrets,
            w.preview
        );
        let r = contract::snapshot::compile(s, w);
        match &r {
            Ok(p) => observe(6, s, &p.encode(), ""),
            Err(e) => observe(6, s, &[], &e[0].id),
        }
        r
    }
    pub fn check_path_source(p: &Path, s: &str) -> contract::CheckReport {
        let r = contract::check_path_source(p, s);
        for diagnostic in &r.diagnostics {
            for fix in &diagnostic.fixes {
                for file in &fix.files {
                    let mut repaired = s.to_owned();
                    let mut ranges = String::new();
                    for edit in file.replacements.iter().rev() {
                        repaired.replace_range(edit.start..edit.end, &edit.text);
                        ranges.push_str(&format!(
                            "{},{},{},",
                            edit.start,
                            edit.end,
                            hex(&edit.text)
                        ));
                    }
                    println!("repair\t{}\t{}\t{}", hex(s), ranges, hex(&repaired));
                }
            }
        }
        observe(7, s, &[], r.diagnostics.first().map_or("", |d| &d.error.id));
        r
    }
    pub fn lean(s: &str, name: &str) -> Result<String, CompileError> {
        let r = contract::lean::lean(s, name);
        match &r {
            Ok(p) => observe(8, s, p.as_bytes(), ""),
            Err(e) => observe(8, s, &[], &e.id),
        }
        r
    }
    type Output = Result<(Plan, Option<contract::SourceMap>), Vec<CompileError>>;
    fn report(kind: u8, r: &Output, src: &str) {
        match r {
            Ok((p, _)) => observe(kind, src, &p.encode(), ""),
            Err(e) => observe(
                kind,
                src,
                &[],
                &e.iter()
                    .map(|d| d.id.as_str())
                    .collect::<Vec<_>>()
                    .join(","),
            ),
        }
    }
    pub fn compile_path_source_all(p: &Path, s: &str, m: bool) -> Output {
        assert!(!m);
        let r = contract::compile_path_source_all(p, s, m);
        report(9, &r, s);
        r
    }
    pub fn compile_path_all(p: &Path, m: bool) -> Output {
        assert!(!m);
        let r = contract::compile_path_all(p, m);
        report(10, &r, &std::fs::read_to_string(p).unwrap());
        r
    }
    pub fn compile_path_advised(
        p: &Path,
        m: bool,
        profile: contract_lower::Profile,
    ) -> contract::Advised {
        assert!(!m);
        let r = contract::compile_path_advised(p, m, profile);
        report(11, &r.compiled.0, &std::fs::read_to_string(p).unwrap());
        r
    }
    pub fn app_text(p: &Path) -> String {
        let r = contract::native::app_text(p);
        fn walk(root: &Path, dir: &Path) {
            for e in std::fs::read_dir(dir).unwrap() {
                let child = e.unwrap().path();
                if child.is_dir() {
                    walk(root, &child);
                } else {
                    println!(
                        "helper\t{}\t{}",
                        child.strip_prefix(root).unwrap().display(),
                        hex(&std::fs::read_to_string(child.as_path()).unwrap())
                    );
                }
            }
        }
        walk(p, p);
        observe(
            12,
            &std::fs::read_to_string(p.join("app.contract")).unwrap(),
            r.as_bytes(),
            "",
        );
        r
    }
    pub fn compile(s: &str) -> Result<Plan, CompileError> {
        let r = contract::compile(s);
        match &r {
            Ok(p) => observe(0, s, &p.encode(), ""),
            Err(e) => observe(0, s, &[], &e.id),
        }
        r
    }
    pub fn compile_path(p: &Path) -> Result<Plan, CompileError> {
        let r = contract::compile_path(p);
        if p.parent()
            .unwrap()
            .file_name()
            .is_some_and(|s| s.to_string_lossy().starts_with("exact3-contract-audit-"))
        {
            for file in ["bad.json", "real.txt", "link.json"] {
                let name = p.with_file_name(file);
                if let Ok(bytes) = std::fs::read_to_string(&name) {
                    let target = name.canonicalize().unwrap();
                    println!(
                        "static\t{file}\t{}\t{}",
                        target.file_name().unwrap().to_string_lossy(),
                        hex(&bytes)
                    );
                }
            }
        }
        let s = std::fs::read_to_string(p).unwrap();
        match &r {
            Ok(p) => observe(1, &s, &p.encode(), ""),
            Err(e) => observe(1, &s, &[], &e.id),
        }
        r
    }
    pub fn compile_path_collection_mapped(p: &Path) -> Result<CompiledCollection, CompileError> {
        let r = contract::compile_path_collection_mapped(p);
        let s = std::fs::read_to_string(p).unwrap();
        match &r {
            Ok(p) => observe(2, &s, &p.envelope, ""),
            Err(e) => observe(2, &s, &[], &e.id),
        }
        r
    }
}
fn main() {
    std::fs::write("calls.bin", "").unwrap();
    std::fs::write("answers.bin", "").unwrap();
    cases::cases();
}
