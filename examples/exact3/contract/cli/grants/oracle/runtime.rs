use contract::CompileError;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

#[path = "app_link.rs"]
mod cli_k;
mod original;
mod ported;
mod reader;
mod reference;

include!("inputs.rs");

static PROBE: OnceLock<(String, String)> = OnceLock::new();
static CALLED: AtomicBool = AtomicBool::new(false);
static PERTURB: AtomicBool = AtomicBool::new(false);

fn substitute(name: &str, mode: &str) -> bool {
    let (selected, fault) = PROBE.get().unwrap();
    selected == name && fault == mode
}

fn observed(name: &str) -> bool {
    if name != PROBE.get().unwrap().0 {
        return false;
    }
    CALLED.store(true, Relaxed);
    PERTURB.load(Relaxed)
}

fn agrees(name: &str, dir: &std::path::Path, text: &str, file: &contract_syntax::File) -> bool {
    match name {
        "literals" => {
            let got = reader::literals(text, true).unwrap();
            let want = reference::literals(text, true).unwrap();
            !want.is_empty()
                && got.len() == want.len()
                && got
                    .into_iter()
                    .zip(want)
                    .all(|(g, w)| (g.text, g.joined, g.grant) == (w.text, w.joined, w.grant))
        }
        "decode_grant" => {
            reader::decode_grant("a\\n", true) == reference::decode_grant("a\\n", true)
        }
        "keys" => {
            let input = reader::literals(text, true).unwrap();
            let expected = reference::literals(text, true).unwrap();
            reader::keys(&input, "secret.keep") == reference::keys(&expected, "secret.keep")
        }
        "kept_names" => ported::kept_names(dir) == original::kept_names(dir),
        "source_use" => {
            ported::source_use(file, "exactMIDI", true)
                == original::source_use(file, "exactMIDI", true)
        }
        "check" => ported::check(file, dir, None) == original::check(file, dir, None),
        _ => unreachable!(),
    }
}

fn main() {
    let mut args = std::env::args().skip(1);
    let name = args.next().unwrap();
    PROBE.set((name.clone(), args.next().unwrap())).unwrap();
    let dir = std::env::temp_dir().join(format!("runtime-{}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    std::fs::write(dir.join("app.json"), "{}").unwrap();
    let text = "export const grants='secret.keep alpha';";
    std::fs::write(dir.join("app.ts"), text).unwrap();
    let file = contract_syntax::parse(RESOURCE).unwrap();
    assert!(agrees(&name, &dir, text, &file));
    let first = CALLED.swap(false, Relaxed);
    // The second call replaces the binding's nonempty result with an
    // empty result. An adapter returning Rust's answer hides this change.
    PERTURB.store(true, Relaxed);
    let unchanged = agrees(&name, &dir, text, &file);
    std::fs::remove_dir_all(dir).unwrap();
    if !first || !CALLED.load(Relaxed) {
        println!("missing {name}");
        std::process::exit(7)
    }
    if unchanged {
        println!("discarded {name}");
        std::process::exit(7)
    }
    println!("used {name}");
}
