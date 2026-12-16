// Run each adapter in isolation. Direct comparisons elsewhere in the
// generator cannot satisfy an armed check. Only mutate a successful
// binding's output, leaving the request and all host arguments intact.
use ses_bindings as k;
use std::fmt::Debug;
use std::fs;
use std::path::Path;

fn observe<T: Debug + Eq>(entry: &str, binding: &'static str, expected: T, call: impl Fn() -> T) {
    if let Some(seed) = std::env::args().nth(2) {
        if let Some(target) = seed
            .strip_prefix("skip_")
            .or_else(|| seed.strip_prefix("replace_"))
        {
            if target != entry {
                return;
            }
        }
    }
    assert_eq!(call(), expected, "baseline {entry}");
    k::watch::arm(binding);
    let changed = call();
    assert!(k::watch::fired() && changed != expected, "bypassed {entry}");
    println!("observed {entry}");
}

pub fn compare() {
    let dir = std::env::temp_dir().join(format!("ses-proof-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    struct Cleanup<'a>(&'a Path);
    impl Drop for Cleanup<'_> {
        fn drop(&mut self) {
            fs::remove_dir_all(self.0).unwrap();
        }
    }
    let _cleanup = Cleanup(&dir);
    let root = dir.join(".exact/child");
    let file = dir.join(".gitignore");
    let read = || {
        let data = fs::read(&file).unwrap();
        fs::remove_file(&file).unwrap();
        data
    };
    observe("socket", "ses_socket", reference::socket(&dir), || {
        adapted::socket(&dir)
    });
    observe(
        "socket_at",
        "ses_socket",
        reference::socket_at(&dir),
        || adapted::socket_at(&dir),
    );
    observe("id", "ses_id", reference::id(&dir).unwrap(), || {
        adapted::id(&dir).unwrap()
    });
    observe(
        "default_dir",
        "ses_default_dir",
        reference::default_dir(&dir).unwrap(),
        || adapted::default_dir(&dir).unwrap(),
    );
    observe(
        "under_session_root",
        "ses_transport_root_step",
        reference::under(&dir, &root),
        || adapted::under_session_root(&dir, &root),
    );
    reference::ignore(&dir).unwrap();
    observe("ignore_session_root", "ses_ignore_body", read(), || {
        adapted::ignore_session_root(&dir).unwrap();
        read()
    });
    observe(
        "absolute",
        "ses_absolute_page",
        std::path::absolute(&dir).unwrap(),
        || adapted::absolute(&dir).unwrap(),
    );
    observe(
        "canonical_destination",
        "ses_destination",
        reference::destination(&root).unwrap(),
        || adapted::canonical_destination(&root).unwrap(),
    );
}
