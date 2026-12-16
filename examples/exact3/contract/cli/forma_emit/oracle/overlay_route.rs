// A valid candidate over an invalid on-disk design must be admitted.
// A bad app must still return its actual compiler diagnostics.
let dir = crate::fe::fixture();
let path = dir.join("app.forma");
let built = dir.join("app.contract");
std::fs::write(&path, "bad on disk").unwrap();
let text = "forma app\n\ntheme\n  ink = #123456\n";
let mut app = contract::forma_params::AppParams::default();
app.failed = true;
for (source, valid) in [("component App\n  view\n    column\n", true), ("component\n", false)] {
    std::fs::write(&built, source).unwrap();
    let expected = crate::forma::admission_with_overlay(
        text, &[], Some((built.clone(), path.clone())),
    ).unwrap();
    assert_eq!(expected.is_empty(), valid);
    let mut lease = contract::FeCache::default();
    let (said, _, header) = checked(&mut lease, text, &path, &built, &dir, &app).unwrap();
    assert_eq!(&header[44..], &[11, 34, 1, b'O']);
    assert_eq!(said.len(), expected.len());
    for (got, (_, _, _, id, message)) in said.iter().zip(expected) {
        assert_eq!(got.id, id);
        assert_eq!(got.message, message);
    }
    let mut refused = vec![];
    let (retry, _, _) = next_css(header, 1, &[], &said, &mut refused);
    assert!(!retry);
}
std::fs::remove_dir_all(dir).unwrap();
