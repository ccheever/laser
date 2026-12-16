use contract::{forma_levels as level_api, forma_params as param_api};
use std::io::Write;
use std::path::Path;
mod loans;
mod k {
    include!("abi/forma.rs");
}

fn snapshot(path: &Path, errors: &[contract::CompileError]) {
    let design = path.with_extension("forma");
    inspect(path, errors, &design, 0)
}
fn observe_design(path: &Path) {
    inspect(path, &[], &path.parent().unwrap().join("bad.forma"), 0)
}
fn inspect(path: &Path, errors: &[contract::CompileError], source: &Path, plan_strings: usize) {
    let app = param_api::params_of(path);
    let text = std::fs::read_to_string(source).ok();
    let vocab = contract_lower::forma_vocab();
    let d = level_api::Designs::read(
        source.file_name().unwrap().to_str().unwrap(),
        text.as_deref(),
        &app,
        &vocab,
    );
    let mut data = loans::Packet::pack(&d);
    let mut groups = vec![0; app.tokens.len()];
    let mut shorts = groups.clone();
    let n = k::cli_components(&data.0, &mut groups, &mut shorts).unwrap();
    let mut seen = Vec::new();
    let mut bytes = vec![0u8; 4096];
    for (i, q) in app.tokens.iter().enumerate() {
        let g = seen
            .iter()
            .position(|id| *id == &q.identity)
            .unwrap_or_else(|| {
                seen.push(&q.identity);
                seen.len() - 1
            });
        assert_eq!(groups[i] as usize, g);
        if app.tokens.len() > 128 {
            let mut ir = serde_json::json!({"tokens":[{"name":q.token}]});
            param_api::hide(&mut ir);
            assert_eq!(
                k::cli_hide(q.token.as_bytes()).unwrap(),
                ir["tokens"].as_array().unwrap().is_empty()
            );
            continue;
        }
        let id = data.param(q);
        for (op, expected) in [(1, d.reaches(q)), (2, d.levels(q))] {
            let size = loop {
                let n = k::cli_fp_answer(&data.0, id, op, 0, &mut bytes).unwrap();
                if n != -1 {
                    break usize::try_from(n).unwrap();
                }
                bytes.resize(bytes.len() * 2, 0);
            };
            let result: Option<serde_json::Value> = serde_json::from_slice(&bytes[..size]).unwrap();
            assert_eq!(result, expected, "{}", q.full);
        }
    }
    assert_eq!(n, seen.len() as i64);
    for e in errors {
        let original = exact_forma::Diagnostic {
            id: Box::leak(e.id.clone().into_boxed_str()),
            line: e.span.line,
            col: e.span.col,
            message: e.message.clone(),
        };
        let design = e.file.as_deref().unwrap_or(path);
        let expected = param_api::located(&original, &app, design);
        let mut slots = vec![0; 10 * app.tokens.len()];
        let mut lengths = vec![0; app.tokens.len()];
        let pairs = loans::pairs(&app);
        let used = k::cli_fp_index(&pairs, &mut slots, &mut lengths).unwrap();
        let mut shown = vec![0; expected.len() + pairs.len() + e.message.len() + 1];
        let n = k::cli_app_params_shown(
            e.message.as_bytes(),
            &pairs,
            &slots,
            &lengths[..used as usize],
            &mut shown,
        )
        .unwrap();
        shown.truncate(usize::try_from(n).unwrap());
        let mut clean = vec![0; shown.len() + 1];
        let n = k::cli_fp_unband(&shown, &mut clean).unwrap();
        clean.truncate(usize::try_from(n).unwrap());
        let mut pos = [0; 2];
        let packet = loans::diagnostics(&app);
        let mut file = vec![0; expected.len()];
        let n =
            k::cli_relocate(&packet.0, original.line, original.col, &mut pos, &mut file).unwrap();
        if n == -4 {
            file = design.to_string_lossy().into_owned().into_bytes()
        } else {
            file.truncate(usize::try_from(n).unwrap())
        }
        bytes.resize(expected.len(), 0);
        let n = k::cli_located(&file, pos[0], pos[1], e.id.as_bytes(), &clean, &mut bytes).unwrap();
        assert_eq!(n, expected.len() as i64);
        assert_eq!(bytes, expected.as_bytes());
    }
    let mut file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open("snapshots.tsv")
        .unwrap();
    writeln!(
        file,
        "{}\t{}\t{}\t{}\t{}",
        std::thread::current().name().unwrap(),
        app.tokens.len(),
        errors.len(),
        app.failed,
        plan_strings
    )
    .unwrap();
}

fn memory(src: &str, errors: &[contract::CompileError], strings: usize) {
    let dir = std::env::temp_dir().join(format!("inline-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("app.contract");
    std::fs::write(&path, src).unwrap();
    inspect(&path, errors, &path.with_extension("forma"), strings);
}
#[macro_export]
macro_rules! capture_format {
    ($src:expr) => {{
        let s = $src;
        crate::memory(s, &[], 0);
        contract_syntax::fmt::format(s)
    }};
}

mod hook {
    pub use contract::*;
    use std::path::Path;
    pub fn compile(src: &str) -> Result<exact_plan::Plan, CompileError> {
        let result = contract::compile(src);
        let mut strings = 0;
        if let Ok(plan) = &result {
            for s in plan.strings.iter() {
                strings += 1;
                for key in ["param", "param.example.com", s] {
                    assert_eq!(
                        super::k::cli_names(s.as_bytes(), key.as_bytes()).unwrap(),
                        contract::forma_uses::names(s, key)
                    );
                }
            }
        }
        super::memory(
            src,
            result.as_ref().err().map_or(&[], std::slice::from_ref),
            strings,
        );
        result
    }
    pub fn compile_path(path: &Path) -> Result<exact_plan::Plan, CompileError> {
        let result = contract::compile_path(path);
        super::snapshot(
            path,
            result.as_ref().err().map_or(&[], std::slice::from_ref),
        );
        result
    }
    pub fn compile_path_all(
        path: &Path,
        mapped: bool,
    ) -> Result<(exact_plan::Plan, Option<SourceMap>), Vec<CompileError>> {
        let result = contract::compile_path_all(path, mapped);
        super::snapshot(path, result.as_ref().err().map_or(&[], Vec::as_slice));
        result
    }
    pub fn source_graph(path: &Path) -> SourceGraph {
        let graph = contract::source_graph(path);
        super::snapshot(path, &[]);
        graph
    }
}
include!("snapshots_mod.rs");
