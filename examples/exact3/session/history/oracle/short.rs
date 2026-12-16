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

// A dense retained map crosses a page inside the first held interval.
// Mix absent, duplicate and out-of-order ticket releases on three pages.
#[cfg(test)]
fn history_release_pages() {
    use exact_engine_api::Engine;
    let dir = tempfile::tempdir().unwrap();
    let app = dir.path().join("app.contract");
    let source = include_str!("state_tests/reader_tests.rs")
        .split("r#\"")
        .nth(1)
        .unwrap()
        .split("\"#")
        .next()
        .unwrap();
    std::fs::write(&app, source).unwrap();
    let engine = exact_core_engine::CoreEngine::from_app(&app, 23).unwrap();
    let mut s = State::new(engine, Box::new(|| unreachable!()), None, "here".into());
    s.handle(Op::Open("/".into())).unwrap();
    s.handle(Op::TakeWork).unwrap();
    let value = s.books.held.values().next().unwrap().clone();
    let report = s.answer_report(value.1.capability.clone(), Reply::Called(Ok(vec![])));
    assert_eq!(report.verdict, Verdict::ReplyRefused);
    s.books.held.clear();
    let mut retained = Books::new();
    for ticket in 0..2049 {
        let mut pair = value.clone();
        pair.1.capability.ticket = ticket;
        if ticket % 2 == 0 {
            s.books.held.insert(ticket, pair.clone());
        }
        if ticket % 3 == 0 || ticket % 2 == 1 {
            retained.held.insert(ticket, pair);
        }
    }
    let mut suffix = s.engine.turns(0);
    assert!(suffix.len() >= 2);
    for turn in &mut suffix {
        turn.released.clear();
    }
    suffix[0]
        .released
        .extend((0..2050).rev().filter(|t| t % 5 != 0));
    suffix[1].released.extend(0..2050);
    let mut lost = s.abandoned_requests(&retained, 0, &suffix, "before");
    lost.sort_by_key(|a| a.why.ticket);
    let expected: Vec<_> = (0..2049).step_by(2).filter(|t| t % 3 != 0).collect();
    assert_eq!(lost.len(), expected.len());
    for (item, ticket) in lost.iter().zip(expected) {
        assert_eq!(item.why.ticket, ticket);
        assert_eq!(
            item.why.issued.turn,
            suffix[usize::from(ticket % 5 == 0)].index
        );
    }
}
