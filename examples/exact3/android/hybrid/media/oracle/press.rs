#[test]
fn ah_ordinary_href_press() {
    // Use the fixture's Shift button through the href entry. It must
    // cause a new frame. The engine allows a previous revision while
    // the shown generation is live. A mismatched generation is stale.
    let plan = contract::compile(AH_PRESS_FIXTURE).unwrap().encode();
    let mut session = Session::boot(
        &plan,
        37,
        exact_engine_api::Viewport {
            width: 390.,
            height: 844.,
            font: 16.,
        },
        exact_engine_api::SafeAreaInsets::default(),
        FixedMeasure,
    )
    .unwrap();
    session.take_and_acknowledge_delta().unwrap();
    let snap = session.snapshot();
    let revision = snap.header.revision;
    let (id, generation) = snap
        .all_reading_order()
        .into_iter()
        .find_map(|id| {
            let item = snap.item(id)?;
            item.children
                .iter()
                .any(|&child| {
                    snap.row::<exact_scene::Text>(child)
                        .is_some_and(|(_, text)| text == "Shift")
                })
                .then_some((id, item.node.generation))
        })
        .unwrap();
    assert_eq!(
        session.press_or_external_href(revision, id, generation, 1),
        None
    );
    let delta = session
        .take_and_acknowledge_delta()
        .expect("fallback press");
    assert!(delta
        .windows(4)
        .any(|p| p == transforms::TRANSFORM_TAIL_MAGIC.to_le_bytes()));
    assert_eq!(
        session.press_or_external_href(revision, id, generation, 2),
        None
    );
    let reset = session
        .take_and_acknowledge_delta()
        .expect("second fallback");
    assert!(reset
        .windows(4)
        .any(|p| p == transforms::TRANSFORM_TAIL_MAGIC.to_le_bytes()));
    let current = session.snapshot().header.revision;
    assert_eq!(
        session.press_or_external_href(current, id, generation + 1, 3),
        None
    );
    assert!(session.take_delta().is_none());
}
