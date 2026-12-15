#[test]
fn nav_boundaries() {
    let mut row = EntryDeltaRow {
        visit: 1,
        node_id: 2,
        outlet: 10,
        col_x: -0.0,
        col_w: 400.0,
        order: 1,
        modal_group: 0,
        column: 0,
        presentation: 0,
        selected: true,
        back_guarded: false,
        is_back_top: true,
        is_back_incoming: true,
    };
    let mut bytes = Vec::new();
    encode_entries_tail(&mut bytes, &[row]);
    for n in 0..=bytes.len() {
        let _ = decode_entries_tail(&bytes[..n]);
    }
    for i in [0, 1, 2, 3, 4, 5, 6, 7, 42, 43] {
        let mut b = bytes.clone();
        b[i] ^= 255;
        let _ = decode_entries_tail(&b);
    }
    bytes.extend([99, 255]);
    let _ = decode_entries_tail(&bytes);
    let _ = decode_entries_tail(&[82, 84, 78, 69, 0, 0, 0, 0]);
    let _ = decode_entries_tail(&[82, 84, 78, 69, 255, 255, 255, 255]);
    let _ = columns_disjoint_for_occlusion(None, None);
    let _ = columns_disjoint_for_occlusion(Some(&row), None);
    let _ = columns_disjoint_for_occlusion(None, Some(&row));
    let rects = [
        ColumnRect {
            column: 0,
            x_px: 0,
            width_px: 0,
            visible: false,
        },
        ColumnRect {
            column: 1,
            x_px: 100,
            width_px: 1,
            visible: true,
        },
    ];
    let mut seed = 0x1212003u32;
    for i in 0..64 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        row.visit = [0, 1, (1 << 63) - 1, 1 << 63, u64::MAX][i % 5];
        row.node_id = seed;
        row.selected = i & 1 != 0;
        row.back_guarded = i & 2 != 0;
        row.is_back_top = i & 4 != 0;
        row.is_back_incoming = i & 8 != 0;
        row.modal_group = if i & 16 == 0 { 0 } else { 1 };
        row.outlet = [0, 10, 10, 11][i % 4];
        row.column = [0, 1, 7, 8, 255][i % 5];
        row.presentation = seed as u8;
        row.col_x = f32::from_bits(seed);
        row.col_w = f32::from_bits([0, 1, 0x80000000, 0x7f800000, 0x7fc00022, 0xff800000][i % 6]);
        let mut tail = Vec::new();
        encode_entries_tail(&mut tail, &[row]);
        let _ = decode_entries_tail(&tail);
        let b = EntryDeltaRow {
            visit: 13,
            node_id: 33,
            modal_group: 0,
            selected: true,
            back_guarded: false,
            is_back_top: true,
            order: 2,
            column: 1,
            outlet: 10,
            ..row
        };
        let _ = columns_disjoint_for_occlusion(Some(&row), Some(&b));
        let _ = columns_disjoint_for_occlusion(Some(&b), Some(&row));
        let mut entries = [row, b];
        let _ = predictive_back_enabled(&entries);
        let popped: &[u64] = match i % 4 {
            0 => &[],
            1 => &[13],
            2 => &[1, 2],
            _ => &[13, 1],
        };
        mark_back_incoming(&mut entries, popped, &rects, i & 32 != 0);
    }
    mark_back_incoming(&mut [], &[13], &[], false);
    let _ = extract_entries_with(&Snapshot::default(), &[], None, None);
}
