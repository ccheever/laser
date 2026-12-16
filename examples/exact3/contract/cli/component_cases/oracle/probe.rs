// Supplemental differential, run with identical sources on each library.
use contract::ComponentTier;
use std::io::Write;
use std::path::{Path, PathBuf};

fn work() -> PathBuf {
    std::env::var_os("COMPONENT_WORK").unwrap().into()
}

#[test]
fn component_corpus() {
    let inputs = std::fs::read(work().join("probe.json")).unwrap();
    let inputs: Vec<(String, String)> = serde_json::from_slice(&inputs).unwrap();
    let mut rows = std::io::BufWriter::new(
        std::fs::File::create(std::env::var_os("COMPONENT_ROWS").unwrap()).unwrap(),
    );
    for (kind, text) in inputs {
        let mut write = |bytes: Vec<u8>| {
            rows.write_all(&(bytes.len() as u64).to_le_bytes()).unwrap();
            rows.write_all(&bytes).unwrap();
        };
        match kind.as_str() {
            "costs" => {
                let mut path = work().join("fixture/app.contract");
                for app in ["shop", "notes", "hello"] {
                    let p = Path::new(env!("CARGO_MANIFEST_DIR"))
                        .join("../../apps")
                        .join(app)
                        .join("app.contract");
                    if text == std::fs::read_to_string(&p).unwrap() {
                        path = p;
                    }
                }
                if path.starts_with(work().join("fixture")) {
                    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
                    std::fs::write(&path, &text).unwrap();
                }
                let (plan, map) = contract::compile_path_mapped(&path).unwrap();
                write(serde_json::to_vec(&map.component_code_costs(&plan)).unwrap());
            }
            "all" => {
                let errors =
                    contract::compile_path_source_all(Path::new("app.contract"), &text, false)
                        .err()
                        .unwrap();
                write(format!("{errors:?}").into_bytes());
            }
            _ => {
                let answer = |result: Result<exact_plan::Plan, contract::CompileError>| match result
                {
                    Ok(p) => p.encode(),
                    Err(e) => e.to_json().into_bytes(),
                };
                if kind == "compile" {
                    write(answer(contract::compile(&text)));
                } else {
                    for tier in [ComponentTier::Defs, ComponentTier::Inline] {
                        write(answer(contract::compile_at_tier(&text, tier)));
                    }
                }
            }
        }
    }
}

#[test]
fn component_entry() {
    let source = "component App\n  view\n    text \"ok\"\n";
    match std::env::var("COMPONENT_ENTRY").unwrap().as_str() {
        "compile" => {
            contract::compile(source).unwrap();
        }
        "compile_inline" => {
            contract::compile_inline(source).unwrap();
        }
        "compile_at_tier" => {
            for tier in [
                ComponentTier::Inline,
                ComponentTier::Defs,
                ComponentTier::Frames,
            ] {
                contract::compile_at_tier(source, tier).unwrap();
            }
        }
        "compile_path_source_all" => {
            let errors =
                contract::compile_path_source_all(Path::new("app.contract"), "component", false)
                    .err()
                    .unwrap();
            assert!(!errors.is_empty());
        }
        "component_code_costs" => {
            let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../apps/hello/app.contract");
            let (p, m) = contract::compile_path_mapped(&path).unwrap();
            assert_eq!(m.component_code_costs(&p), vec![("Hello".into(), 1, 8)]);
        }
        _ => unreachable!(),
    }
}
