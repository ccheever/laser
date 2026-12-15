#[link(name = "corpus", kind = "static")]
extern "C" {}
#[allow(dead_code, unused_imports)]
mod lc {
    include!(concat!(env!("LC_LIB"), "/corpus.rs"));
}
#[path = "../src/box_page.rs"]
mod forwarded;
#[path = "../src/lc_original.rs"]
mod stock;

#[test]
fn child_traces() {
    use std::{env, fs, panic, path::PathBuf};
    let fake = PathBuf::from(env::var("LC_FAKE").unwrap());
    let file = fake.join("received");
    env::set_var("LC_TRACE", &file);
    for name in ["spawn", "close", "exit", "bad", "empty", "valid"] {
        env::set_var("LC_MODE", name);
        env::set_var(
            "PATH",
            if name == "spawn" {
                fake.join("missing")
            } else {
                fake.clone()
            },
        );
        let markup = if name == "close" {
            "x".repeat(4 << 20)
        } else {
            "sample π".into()
        };
        let page = stock::page(&markup, "prepare();");
        assert_eq!(page, forwarded::page(&markup, "prepare();"));
        let mut outcomes = Vec::new();
        for read in [stock::read, forwarded::read] {
            let _ = fs::remove_file(&file);
            let rows = panic::catch_unwind(|| read(&page)).ok();
            let sent = fs::read(&file).ok();
            assert_eq!(rows.is_some(), matches!(name, "empty" | "valid"));
            if matches!(name, "spawn" | "close") {
                assert!(sent.is_none());
            } else {
                assert_eq!(sent.as_deref(), Some(page.as_bytes()));
            }
            outcomes.push((rows, sent));
        }
        assert_eq!(outcomes[0], outcomes[1], "{name}");
    }
}
