#[test]
fn ah_subscription_replaced() {
    let mut snap = Snapshot::default();
    let mut rev = Revision::default();
    rev.header.schema = exact_scene::SCHEMA;
    rev.header.session = 1;
    rev.header.revision = 1;
    rev.header.whole = 1;
    rev.header.roots = 1;
    rev.children = vec![1, 2];
    rev.nodes = vec![
        exact_scene::Node {
            node: 1,
            generation: 1,
            kind: exact_scene::Kind::Box as u32,
            children_offset: 1,
            children_count: 1,
            ..Default::default()
        },
        exact_scene::Node {
            node: 2,
            generation: 1,
            kind: exact_scene::Kind::Box as u32,
            ..Default::default()
        },
    ];
    rev.colour_roles = vec![ColourRoles {
        node: 2,
        text: ColourRole::AccentColorText,
        ..Default::default()
    }];
    snap.apply(&rev).unwrap();
    let mut state = DynamicColourState::default();
    let changed = collect_role_invalidations(&snap, &rev, &[], &[], &mut state);
    assert_eq!(changed, [2, 2]);
    assert_eq!(state.accent_text_nodes[&2], [2, 1]);
    let changed = collect_role_invalidations(&snap, &Revision::default(), &[1], &[], &mut state);
    assert_eq!(changed, [2]);
    let mut remove = Revision::default();
    remove.removals.push(exact_scene::Removal {
        table: Table::Node as u32,
        key: 2,
        ..Default::default()
    });
    collect_role_invalidations(&snap, &remove, &[], &[], &mut state);
    assert!(state.accent_text_nodes.is_empty() && state.accent_ancestors.is_empty());
}

#[test]
fn ah_subscription_clear() {
    let mut state = DynamicColourState::default();
    state.set_accent_text(8, vec![8, 3, 0]);
    state.set_accent_text(5, vec![5, 3, 0]);
    assert!(!state.accent_text_nodes.is_empty());
    assert_eq!(state.accent_text_nodes[&8], [8, 3, 0]);
    state.clear_accent_text();
    assert!(state.accent_text_nodes.is_empty() && state.accent_ancestors.is_empty());
}
