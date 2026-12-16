pub use exact_session::api;
mod client;
mod directories;
mod ses_bindings;
pub use directories::socket;
mod lines;
use exact_engine_api::{CapabilityInfo, Engine, Kind};

fn main() {
    // session/origin calls this public, single-loan K entry directly.
    assert!(ses_bindings::ses_under_root(b"/a", b"/a/b").unwrap());
    assert!(!ses_bindings::ses_under_root(b"/a", b"/ab").unwrap());
    let dir = tempfile::tempdir().unwrap();
    let app = dir.path();
    // Assert the externally observed values even when a host call would
    // accidentally clean up the remaining descriptor at the end of scope.
    assert_eq!(
        directories::id(app).unwrap(),
        exact_session::id(app).unwrap()
    );
    assert_eq!(
        directories::default_dir(app).unwrap(),
        exact_session::default_dir(app).unwrap()
    );
    let root = app.join(".exact");
    let child = root.join("s");
    assert_eq!(socket(&child), exact_session::socket(&child));
    assert!(directories::under_session_root(app, &child));
    assert!(!directories::under_session_root(app, &app.join("other")));
    assert_eq!(
        directories::canonical_destination(&child).unwrap(),
        app.canonicalize().unwrap().join(".exact/s")
    );
    for raw in [
        "",
        "relative/path",
        "//two",
        ".//./parent/../tail/",
        "///many",
    ] {
        let p = std::path::Path::new(raw);
        let expected = std::path::absolute(p)
            .map(|p| p.into_os_string())
            .map_err(|e| (e.kind(), e.to_string()));
        let actual = directories::absolute(p)
            .map(|p| p.into_os_string())
            .map_err(|e| (e.kind(), e.to_string()));
        assert_eq!(actual, expected, "{raw:?}");
    }
    std::fs::create_dir(&root).unwrap();
    let alias = app.join("alias");
    std::os::unix::fs::symlink(app, &alias).unwrap();
    assert!(directories::under_session_root(&alias, &child));
    assert!(!directories::under_session_root(&alias, &app.join("other")));
    directories::ignore_session_root(&root).unwrap();
    assert_eq!(std::fs::read(root.join(".gitignore")).unwrap(), b"*\n");
    let long = std::path::PathBuf::from("a".repeat(131073));
    assert!(directories::under_session_root(
        &long,
        &long.join(".exact/x")
    ));
    assert_eq!(socket(&long), exact_session::socket(&long));
    let c = CapabilityInfo {
        session: 2,
        ticket: 1,
        generation: 3,
        owner: 7,
        kind: Kind::Subscription,
    };
    assert_eq!(client::Client::info(&c), c);
    lines::main();
}
