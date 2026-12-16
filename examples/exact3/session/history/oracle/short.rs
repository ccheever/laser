// Both readers receive the same incomplete engine suffix. Push a valid
// checkpoint for each journal slot while withholding the engine turn.
#[cfg(test)]
fn history_short_turns() {
    let dir = tempfile::tempdir().unwrap();
    let app = dir.path().join("app.contract");
    std::fs::write(&app, include_str!("../tests/scroll/app.contract")).unwrap();
    let engine = exact_core_engine::CoreEngine::from_app(&app, 23).unwrap();
    let mut s = State::new(engine, Box::new(|| unreachable!()), None, "here".into());
    assert!(matches!(
        s.handle(Op::Open("/".into())).unwrap(),
        crate::api::Answer::Opened(Ok(_))
    ));
    let before = s.record(&Range::Since(None)).unwrap();
    assert!(!before.is_empty());
    let key = s.checkpoint();
    for tail in [1, 2, 3] {
        let (moved, digest) = *s.digests.last().unwrap();
        s.digests.push((moved + 1, digest ^ tail));
        s.journal.push(Entry::Edit);
        let missing = s.checkpoint();
        assert_eq!(s.record(&Range::Since(None)).unwrap(), before);
        for range in [
            Range::Since(Some(key.clone())),
            Range::At(missing),
            Range::Last,
        ] {
            assert!(s.record(&range).unwrap().is_empty(), "{range:?}");
        }
    }
    let rank = s.journal.len();
    s.between
        .extend((0..513).map(|_| (rank, super::Between::ResetPresentation)));
    assert_eq!(s.record(&Range::Since(None)).unwrap(), before);
    assert!(s.record(&Range::Last).unwrap().is_empty());
}
