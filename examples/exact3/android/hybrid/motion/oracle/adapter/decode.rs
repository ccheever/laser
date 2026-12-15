fn decode_reorder_sync(wire: &[u8]) -> Option<(Vec<ReorderListDesc>, Vec<ReorderHandleDesc>)> {
    let mut loan = vec![0; wire.len()];
    let n = k::ah_gestures_sync_reorder_bytes(wire, &mut loan).unwrap();
    if n == 0 {
        return None;
    }
    let mut rows = loan[..n as usize].iter().copied();
    let mut word = || rows.next().unwrap();
    let text = |i: u32, n: u32| {
        std::str::from_utf8(&wire[i as usize..][..n as usize])
            .unwrap()
            .to_owned()
    };
    let coord = |v| f64::from(f32::from_bits(v));
    let mut lists = Vec::new();
    for _ in 0..word() {
        let list_node = word().into();
        let total_count = word() as usize;
        let viewport_origin = [coord(word()), coord(word())];
        let viewport_size = [coord(word()), coord(word())];
        let scroll_y = coord(word());
        let max_scroll_y = coord(word());
        let content_extent = coord(word());
        let list_id = text(word(), word());
        let group = match text(word(), word()) {
            s if s.is_empty() => None,
            s => Some(s),
        };
        let mut slots = Vec::new();
        for _ in 0..word() {
            slots.push(ReorderSlot {
                row_node: word().into(),
                logical_index: word() as usize,
                y: coord(word()),
                height: coord(word()),
                key: text(word(), word()),
            });
        }
        lists.push(ReorderListDesc {
            list_node,
            total_count,
            document_x: viewport_origin[0],
            top_clip: 0.,
            first_y: 0.,
            viewport_origin,
            viewport_size,
            scroll_y,
            max_scroll_y,
            content_extent,
            list_id,
            group,
            slots,
        });
    }
    let mut handles = Vec::new();
    for _ in 0..word() {
        handles.push(ReorderHandleDesc {
            handle_node: word().into(),
            row_node: word().into(),
            list_node: word().into(),
            disabled: word() != 0,
        });
    }
    assert!(rows.next().is_none());
    Some((lists, handles))
}
