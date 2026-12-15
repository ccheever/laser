// Included inside the original and overlaid private reader modules.
pub fn audit_probe() -> String {
    use subject::{lower::template, record};
    let lengths = [" 1.25px ", "-3", "bad"].map(|s| length(Value::Str(s)));
    let templates = [("0 0 24 24", "M0 0L1 1"), ("bad", "M0 0"), ("0 0 1 1", "!")]
        .map(|(bounds, path)| template(bounds, path, false).map(|r| record::encode(&r)));
    let mut record = template("0 0 1 1", "M0 0L1 1", true).unwrap();
    let decoded = record::decode_runtime(&record::encode(&record)).unwrap();
    assert_eq!(record::encode(&decoded), record::encode(&record));
    let segments = [65535,65536,65537].map(|n| {
        let mut r = record.clone();
        let shape = r.nodes.iter_mut().find_map(|node| node.shape.as_mut()).unwrap();
        shape.geometry = record::Geometry::Path(vec![record::Seg::Close;n]);
        record::try_encode(&r).map(|v| v.len())
    });
    record.label = Some("a".repeat(65536));
    let failure = record::try_encode(&record).unwrap_err();
    format!("{lengths:?} {templates:?} {segments:?} {failure:?}")
}
