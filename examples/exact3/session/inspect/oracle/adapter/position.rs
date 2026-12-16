fn position(place: &str) -> Option<SourcePosition> {
    let p = k::ses_lookup(place.as_bytes()).unwrap();
    (p.kind != 0).then(|| SourcePosition {
        file: place[..p.file as usize].into(),
        line: p.line,
        col: (p.kind == 2).then_some(p.col),
    })
}
