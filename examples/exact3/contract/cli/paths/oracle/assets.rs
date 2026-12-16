#![allow(dead_code)]
pub use contract_lower::LowerError;
mod asset_paths;
mod bundled;
mod symbols;
mod targets;
use contract::CompileError;
use exact_plan::Plan;
use std::{fs, io::Write, path::Path};

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn record(line: String) {
    // The pinned rerun_if_changed test captures its child's stdout.
    let mut file = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open("asset.actual")
        .unwrap();
    writeln!(file, "{line}").unwrap();
}

fn inventory(base: &Path, dir: &Path, policy: &contract::WorkspacePolicy) {
    let mut paths: Vec<_> = fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .collect();
    paths.sort();
    for path in paths {
        let rel = path.strip_prefix(base).unwrap().to_str().unwrap();
        if path.is_dir() {
            record(format!("directory\t{rel}"));
            inventory(base, &path, policy);
        } else {
            let data = fs::read(&path).unwrap();
            let status = match policy.read_relative_file(rel, 65536) {
                Ok((full, key, text)) => {
                    assert_eq!(full, path);
                    assert_eq!(key, rel);
                    assert_eq!(text.as_bytes(), data);
                    10
                }
                Err(e) if e.kind() == std::io::ErrorKind::InvalidData => 16,
                Err(e) => panic!("{rel} {e}"),
            };
            let raw = if data.is_empty() {
                "-".to_owned()
            } else {
                hex(&data)
            };
            record(format!("file\t{rel}\t{status}\t{raw}"));
        }
    }
}

fn capture_inputs(op: &str, path: Option<&Path>, source: &str) {
    let root = path.map(|p| p.parent().unwrap());
    record(format!("call\t{op}"));
    let mut file = contract_syntax::parse(source).unwrap();
    if let Some(dir) = root {
        let policy = contract::WorkspacePolicy::new(dir, 65536, 131072).unwrap();
        inventory(dir, dir, &policy);
        if !file.uses.is_empty() {
            // The one two-file input is a single unaliased Logo component.
            assert_eq!(file.uses.len(), 1);
            assert!(source.starts_with("use Logo from \"./logo.contract\"\n"));
            let logo = fs::read_to_string(dir.join("logo.contract")).unwrap();
            file.components
                .extend(contract_syntax::parse(&logo).unwrap().components);
            file.uses.clear();
        }
    } else {
        record(format!("memory\t{}", hex(source.as_bytes())));
    }
    let view = contract_syntax::inline(&file).unwrap();
    let mut images = Vec::new();
    let mut seen = Vec::new();
    bundled::sources(&view, |what, literal, span| {
        record(format!(
            "literal\t{what}\t{}\t{}\t{}\t{}\t{}",
            hex(literal.as_bytes()),
            span.line,
            span.col,
            span.end_col,
            span.source_id
        ));
        if what == "image source" {
            if !seen.contains(&(literal.clone(), span)) {
                seen.push((literal.clone(), span));
                images.push(literal);
            }
        }
    });
    let native = targets::targets(root, None).iter().any(|t| t.name != "web");
    record(format!("native\t{native}"));
    if let Some(dir) = root {
        for relative in contract_lower::image_svg_paths(&file) {
            record(format!("watch\t{relative}"));
        }
        for image in images {
            let Some(name) = bundled::svg_path(&image) else {
                continue;
            };
            let Ok(bytes) = fs::read(dir.join(name)) else {
                record(format!("unavailable\t{image}"));
                continue;
            };
            let raster = bundled::raster(&bytes);
            record(format!("image\t{image}\t{raster}"));
            if raster {
                continue;
            }
            let parsed = String::from_utf8(bytes)
                .map_err(|e| e.to_string())
                .and_then(|text| exact_svg_file::parse(&text).map_err(|e| e.to_string()));
            match parsed {
                Ok(doc) => {
                    for warning in doc.warnings {
                        record(format!("parser\tfalse\t{}", hex(warning.as_bytes())))
                    }
                }
                Err(error) => record(format!("parser\ttrue\t{}", hex(error.as_bytes()))),
            }
        }
    }
}

fn begin(op: &str, path: &Path) {
    assert_eq!(path.file_name().unwrap(), "app.contract");
    capture_inputs(op, Some(path), &fs::read_to_string(path).unwrap());
}

fn diagnostics(kind: &str, errors: &[CompileError]) {
    for e in errors {
        if matches!(e.id.as_str(), "lower-asset-path" | "lower-image-svg") {
            record(format!(
                "{kind}\t{}\t{}\t{}",
                e.id,
                e.span.line,
                hex(e.message.as_bytes())
            ));
        }
    }
}

mod capture {
    use super::*;
    pub fn compile(s: &str) -> Result<Plan, CompileError> {
        capture_inputs("compile", None, s);
        contract::compile(s)
    }
    pub fn compile_path(p: &Path) -> Result<Plan, CompileError> {
        begin("compile_path", p);
        contract::compile_path(p)
    }
    pub fn compile_path_all(
        p: &Path,
        mapped: bool,
    ) -> Result<(Plan, Option<contract::SourceMap>), Vec<CompileError>> {
        assert!(!mapped);
        begin("all", p);
        let r = contract::compile_path_all(p, mapped);
        if let Err(e) = &r {
            diagnostics("error", e)
        }
        r
    }
    pub fn compile_path_all_warned(p: &Path, mapped: bool) -> contract::Warned {
        assert!(!mapped);
        begin("warned", p);
        let r = contract::compile_path_all_warned(p, mapped);
        if let Err(e) = &r.0 {
            diagnostics("error", e)
        }
        diagnostics("warning", &r.1);
        r
    }
    pub fn source_graph(p: &Path) -> contract::SourceGraph {
        begin("graph", p);
        let graph = contract::source_graph(p);
        for (kind, path) in graph
            .sources
            .iter()
            .map(|s| ("read", &s.path))
            .chain(graph.consulted.iter().map(|p| ("consulted", p)))
        {
            if path.extension().is_some_and(|s| s == "svg") {
                record(format!(
                    "{kind}\t{}",
                    path.strip_prefix(p.parent().unwrap()).unwrap().display()
                ));
            }
        }
        graph
    }
    pub fn rerun_if_changed(p: &Path) {
        begin("rerun", p);
        contract::rerun_if_changed(p)
    }
}

fn main() {
    let tests: &[(&str, fn())] = include!("asset_names.rs");
    if std::env::var_os("EXACT_TEST_SVG_RERUN").is_some() {
        let wanted = std::env::args().nth(2).unwrap();
        let name = wanted.strip_prefix("asset_paths::").unwrap();
        tests.iter().find(|t| t.0 == name).unwrap().1();
        return;
    }
    fs::write("asset.actual", "").unwrap();
    for (name, test) in tests {
        record(format!("case\t{name}"));
        test();
    }
    print!("{}", fs::read_to_string("asset.actual").unwrap());
}
