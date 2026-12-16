#[test]
fn ah_view_paths_remember_cover() {
    let plan = compile_map_plan();
    let mut session = Session::boot(
        &plan,
        1,
        Viewport {
            width: 390.,
            height: 844.,
            font: 16.,
        },
        SafeAreaInsets::default(),
        FixedMeasure,
    )
    .unwrap();
    let _ = session.take_and_acknowledge_delta().unwrap();
    let s = &session.snapshot;
    let live = &session.live_native_views;
    let id = *live.iter().next().unwrap();
    assert!(crate::ah_nv_index::has(live, id));
    let parent = s.parent(id).unwrap();
    let mut cover = std::collections::BTreeSet::new();
    let mut sent = Default::default();
    super::record_native_view_path_flags(s, &cover, live, &mut sent);
    assert_eq!(sent[&parent], (false, false));
    assert!(super::collect_native_view_flag_updates(s, &cover, None, live, &sent).is_empty());
    cover.insert(parent);
    assert_eq!(
        super::collect_native_view_flag_updates(s, &cover, None, live, &sent),
        [parent]
    );
    super::record_native_view_path_flags(s, &cover, live, &mut sent);
    assert_eq!(sent[&parent], (true, true));
    assert!(super::collect_native_view_flag_updates(s, &cover, None, live, &sent).is_empty());
    cover.clear();
    assert_eq!(
        super::collect_native_view_flag_updates(s, &cover, None, live, &sent),
        [parent]
    );
}
