use exact_grants::{process::SpawnTarget, PathPrefix, WindowsPath};
#[test]
fn typed_prefix_and_limits() {
    let w = WindowsPath {
        drive: 255,
        parts: vec!["x/y".into(), "".into(), "z".into()],
    };
    assert_eq!(w.prefix(0), "ÿ:/");
    assert_eq!(w.prefix(1), "ÿ:/x/y");
    assert_eq!(w.spelling(), "ÿ:/x/y//z");
    for n in [4, u32::MAX as usize, u32::MAX as usize + 1, usize::MAX] {
        assert!(std::panic::catch_unwind(|| w.prefix(n)).is_err());
    }
}
#[test]
fn explicit_targets() {
    for name in ["", "/x", "..", "a\0", "x\\y"] {
        let t = SpawnTarget::Name(name.to_string());
        assert!(t.admits(&format!("path:{name}")));
        assert!(!t.admits(name));
    }
    let t = SpawnTarget::Path(PathPrefix::new("doc:/x").unwrap());
    assert!(t.admits("doc:/x/y"));
    assert!(!t.admits("doc:/xx"));
}
