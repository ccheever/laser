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

static PROBE: OnceLock<(String, bool)> = OnceLock::new();
static CALLED: AtomicBool = AtomicBool::new(false);

fn substitute(name: &str) -> bool {
    let (selected, rust) = PROBE.get().unwrap();
    *rust && selected == name
}

fn observed(name: &str) {
    if name == PROBE.get().unwrap().0 {
        CALLED.store(true, Relaxed);
    }
}

fn main() {
    let mut args = std::env::args().skip(1);
    let name = args.next().unwrap();
    PROBE
        .set((name.clone(), args.next().unwrap() == "rust"))
        .unwrap();
    let dir = std::env::temp_dir().join(format!("runtime-{}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    std::fs::write(dir.join("app.json"), "{}").unwrap();
    let text = "export const grants='secret.keep alpha';";
    std::fs::write(dir.join("app.ts"), text).unwrap();
    let file = contract_syntax::parse(RESOURCE).unwrap();
    match name.as_str() {
        "literals" => {
            let got = reader::literals(text, true).unwrap();
            let want = reference::literals(text, true).unwrap();
            assert_eq!(got.len(), want.len());
            for (g, w) in got.into_iter().zip(want) {
                assert_eq!((g.text, g.joined, g.grant), (w.text, w.joined, w.grant));
            }
        }
        "decode_grant" => assert_eq!(
            reader::decode_grant("a\\n", true),
            reference::decode_grant("a\\n", true)
        ),
        "keys" => {
            let input = reader::literals(text, true).unwrap();
            let expected = reference::literals(text, true).unwrap();
            assert_eq!(
                reader::keys(&input, "secret.keep"),
                reference::keys(&expected, "secret.keep")
            );
        }
        "kept_names" => assert_eq!(ported::kept_names(&dir), original::kept_names(&dir)),
        "source_use" => assert_eq!(
            ported::source_use(&file, "exactMIDI", true),
            original::source_use(&file, "exactMIDI", true)
        ),
        "check" => assert_eq!(
            ported::check(&file, &dir, None),
            original::check(&file, &dir, None)
        ),
        _ => unreachable!(),
    }
    std::fs::remove_dir_all(dir).unwrap();
    if !CALLED.load(Relaxed) {
        println!("missing {name}");
        std::process::exit(7)
    }
    println!("called {name}");
}
