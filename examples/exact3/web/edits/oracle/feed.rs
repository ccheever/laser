// Re-exercise the private trial for the one publication that differed
// in an intermediate run. This is a sibling test in a scratch copy.
include!("corpus.rs");

#[test]
fn repeat_feed_shadow() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../apps/web-fixture/feed");
    let kind = KINDS[4];
    for attempt in 0..20 {
        let scratch = tempfile::tempdir().unwrap();
        let app = scratch.path().join("app");
        copy(&path, &app);
        let source = fs::read_to_string(app.join("app.contract")).unwrap();
        let design = app.join("app.forma");
        let original = fs::read_to_string(&design).ok();
        let text = kind.design(original.as_deref()).unwrap().unwrap();
        fs::write(design, text).unwrap();
        let cases = candidates(&source, kind);
        let answer = trial(&app, &scratch.path().join("output"), kind, &cases[0]);
        assert!(answer.is_ok(), "attempt {attempt}: {answer:?}");
    }
}
