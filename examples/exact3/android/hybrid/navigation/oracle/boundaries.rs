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

#[test]
fn nav_extra_boundaries() {
    // Loan a real multi-column snapshot in both cfg selections. A
    // portable row without a node is selected only by an explicit range.
    use exact_scene::{Item, Node, Producer, Tables};
    let mut tables = Tables::default();
    tables.roots = vec![7, 8, 9, 10];
    for node in 7..=10 {
        tables.items.push(Item {
            node: Node {
                node,
                generation: 1,
                ..Default::default()
            },
            children: vec![],
        });
    }
    for (visit, node, order, col) in [(1, 7, 2, 0), (2, 8, 1, 1), (3, 0, 3, 1), (4, 9, 0, 2)] {
        #[allow(unused_mut)]
        let mut e = Entry::new(visit, node, 10, order, 1, 1, 0, col).with_back_guarded(visit == 2);
        #[cfg(exact_native)]
        if visit == 2 || visit == 4 {
            e.presented_stack = 1;
        }
        tables.sides.entries.insert(visit, (e, String::new()));
    }
    let mut p = Producer::new(1, 1).unwrap();
    p.walked(tables).unwrap().unwrap();
    let cols = [
        ColumnRect {
            column: 0,
            x_px: 500,
            width_px: 500,
            visible: false,
        },
        ColumnRect {
            column: 0,
            x_px: 1,
            width_px: u32::MAX,
            visible: true,
        },
        ColumnRect {
            column: 1,
            x_px: 0,
            width_px: 200,
            visible: true,
        },
        ColumnRect {
            column: 1,
            x_px: 199,
            width_px: 99,
            visible: true,
        },
    ];
    for range in [None, Some(0..0), Some(1..2), Some(2..4)] {
        for n in 0..=4 {
            extract_entries_with(p.snapshot(), &cols[..n], range.clone(), Some(2));
        }
    }
    let base = EntryDeltaRow {
        visit: 1,
        node_id: 5,
        outlet: 10,
        col_x: 0.0,
        col_w: 0.0,
        order: 1,
        modal_group: 0,
        column: 0,
        presentation: 0,
        selected: true,
        back_guarded: false,
        is_back_top: false,
        is_back_incoming: false,
    };
    let top = EntryDeltaRow {
        visit: 4,
        node_id: 8,
        order: 5,
        outlet: 40,
        modal_group: 1,
        is_back_top: true,
        ..base
    };
    for outlet in [10, 11] {
        for width in [-0.0, 0.0, 1.0, f32::NAN] {
            let other = EntryDeltaRow {
                visit: 2,
                node_id: 6,
                column: 1,
                outlet,
                col_w: 400.0,
                ..base
            };
            let first = EntryDeltaRow {
                col_w: width,
                ..base
            };
            mark_back_incoming(&mut [first, other, top], &[4], &[], false);
        }
    }

    let replacement = EntryDeltaRow {
        node_id: 55,
        ..base
    };
    mark_back_incoming(&mut [base, replacement, top], &[4], &[], false);
    mark_back_incoming(&mut [replacement, base, top], &[4], &[], false);

    // A discarded or placeholder sibling cannot turn a zero-width row
    // into the hidden half of a split.
    for visit in [2, (1 << 63) | 2] {
        let sibling = EntryDeltaRow {
            visit,
            node_id: 6,
            column: 1,
            col_w: 400.0,
            ..base
        };
        mark_back_incoming(&mut [base, sibling, top], &[4, 2], &[], false);
        mark_back_incoming(&mut [base, sibling, top], &[4], &[], false);
    }
    for column in [7, 8, 255] {
        let candidate = EntryDeltaRow { column, ..base };
        let rect = ColumnRect {
            column,
            x_px: 0,
            width_px: 0,
            visible: false,
        };
        mark_back_incoming(&mut [candidate, top], &[4], &[rect], false);
    }
    for candidate in [
        EntryDeltaRow {
            selected: false,
            ..base
        },
        EntryDeltaRow { node_id: 0, ..base },
        EntryDeltaRow {
            node_id: top.node_id,
            ..base
        },
    ] {
        mark_back_incoming(&mut [candidate, top], &[4], &[], false);
    }
}
