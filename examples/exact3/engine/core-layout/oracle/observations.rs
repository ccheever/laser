pub fn observation(a: &[u32]) -> Vec<u32> {
    let mut d = inspectable_driver();
    d.begin();
    let id = SlotId::initial(1);
    assert!(d
        .mount(
            id,
            None,
            LayoutKind::Container,
            &ComputedStyle::default(),
            "",
            None
        )
        .unwrap());
    let mut state = Observations::default();
    state.readers.insert(id, Depths::default());
    state.owners.insert(
        id,
        OwnerBlock {
            size: Constraints::new(50, a[0] as i32),
            band: [0; 4],
            keyboard: Some(a[3] as i32),
            cover: true,
            reserved: 0,
            minimum_margins: None,
            regions: None,
        },
    );
    let meta = d.nodes.find_mut(&slot_key(id)).unwrap();
    meta.participates = true;
    meta.placed_offset.y = LayoutUnit::from_raw(a[1] as i32);
    meta.size.height = LayoutUnit::from_raw(a[2] as i32);
    let depth = d.changed_depth(&state, id).unwrap_or_default().insets[4];
    let shift = Expansion {
        policy: a[4] as u16,
        by: [0, 0, a[5] as i32, 0],
        ..Default::default()
    }
    .shift();
    while d.rollback().is_none() {}
    vec![depth as u32, shift as u32]
}
