// Each comparison has an input where replacing an adapter entry with
// immediate success (or the empty answer) changes a Rust observation.
fn profile_probe(which: &str) -> bool {
    use exact_kernel_style::{PropId, StyleId};
    let parse = |s: &str| contract_syntax::parse(s).unwrap();
    let canvas = parse("component A\n  view\n    canvas\n");
    let m = Manifest {
        json: serde_json::json!({"file_handlers":[{"accept":{"Text/X":[".X"]}}]}),
        ..Default::default()
    };
    match which {
        "terminal_admission" => {
            terminal::admission(StyleId::PaddingTop) == Some(terminal::Admission::Cell)
        }
        "terminal_check" => terminal::check(&canvas).unwrap_or_default_err_id() == "terminal-tag",
        "orientationlock_check_manifest" => {
            orientationlock::check_manifest(
                &parse("component A\n  view\n    dialog orientationlock=\"portrait\"\n"),
                &m,
            )
            .unwrap_or_default_err_id()
                == "orientationlock-in-top-layer"
        }
        "picker_handled" => picker::handled(&m) == ["text/x", ".x"],
        "picker_check_manifest" => {
            picker::check_manifest(
                &parse("component A\n  view\n    input type=\"file\" accept=\".docx\"\n"),
                &m,
            )
            .unwrap_or_default_err_id()
                == "bake-picker-accept"
        }
        "watch_admits" => watch::admits(StyleId::Width),
        "watch_admits_prop" => PropId::ALL.into_iter().any(watch::admits_prop),
        "watch_check" => watch::check(&canvas).unwrap_or_default_err_id() == "watch-tag",
        _ => {
            let dir = std::env::temp_dir().join(format!("profiles-probe-{}", std::process::id()));
            std::fs::create_dir_all(&dir).unwrap();
            std::fs::write(
                dir.join("app.json"),
                r#"{"name":"W","app":{"id":"dev.exact.w","name":"W"}}"#,
            )
            .unwrap();
            let path = dir.join("watch.contract");
            let text = "component Root\n  view\n    text \"hi\"\n";
            std::fs::write(&path, text).unwrap();
            let entry = manifest::WatchEntry {
                source: "watch.contract".into(),
                component: "Other".into(),
            };
            let capture = contract_lower::CaptureSites::Mapped;
            let error = match which {
                "watch_compile_watch" => watch::compile_watch(&dir, &entry).err(),
                "watch_compile_watch_with_sites" => {
                    watch::compile_watch_with_sites(&dir, &entry, capture).err()
                }
                "watch_compile_loaded_watch" => {
                    let (file, sources) =
                        sources::load(&path, text, &app_root(&dir.join("app.json")).unwrap())
                            .unwrap();
                    watch::compile_loaded_watch(&dir, &entry, capture, file, sources).err()
                }
                _ => panic!("unknown probe"),
            };
            std::fs::remove_dir_all(dir).unwrap();
            error.is_some_and(|e| {
                e.len() == 1 && e[0].id == "watch-component" && e[0].file.as_deref() == Some(&path)
            })
        }
    }
}
trait ProfileProbe {
    fn unwrap_or_default_err_id(self) -> String;
}
impl ProfileProbe for Result<(), Vec<CompileError>> {
    fn unwrap_or_default_err_id(self) -> String {
        self.err()
            .and_then(|e| e.into_iter().next())
            .map(|e| e.id)
            .unwrap_or_default()
    }
}
fn main() {
    let name = std::env::args().nth(1).unwrap();
    let stock = std::env::args().nth(2).as_deref() == Some("stock");
    let correct = if stock { stock_probe(&name) } else { profile_probe(&name) };
    if !correct {
        println!("mismatch {name}");
        std::process::exit(7)
    }
    if !cli_k::visited(&name) {
        println!("skipped {name}");
        std::process::exit(8)
    }
}
