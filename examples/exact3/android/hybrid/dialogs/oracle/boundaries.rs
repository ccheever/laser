#[test]
fn ah_dialog_boundaries() {
    let mut s = DialogHostState::default();
    let snap = Snapshot::default();
    s.open = vec![(4, 1), (3, 2), (7, 4)];
    assert!(s.is_open(4));
    assert!(!s.is_open(8));
    assert_eq!(s.open_ids(), [4, 3, 7]);
    assert!(s.blocks_background_node(&snap, 42));
    assert!(!s.blocks_background_node(&snap, 7));
    for command in 0..8 {
        for target in [4, 8] {
            s.deferred_invokers = vec![PendingInvokerTransition { target, command }];
            assert_eq!(
                s.has_pending_open(),
                command == 1 || command == 4 || command == 6 && target == 8
            );
        }
    }
    assert_eq!(s.close_dialog(1), None);
    assert_eq!(s.close_dialog(3), Some(vec![(7, 4), (3, 2)]));
    assert!(!s.open_dialog(&snap, 4));
    assert_eq!(s.reconcile(&snap), (vec![(4, 1)], true));
    s.hidden_roots.insert(6);
    assert!(s.hidden_roots.contains(&6));
    s.projection_dirty = false;
    s.clear_cache();
    assert!(s.hidden_roots.is_empty() && s.projection_dirty);
    assert!(!DialogHostState::is_commanded_dialog(&snap, 0));
    let mut b = DIALOG_TAIL_MAGIC.to_le_bytes().to_vec();
    b.extend(1u32.to_le_bytes());
    b.extend(4u32.to_le_bytes());
    b.extend(5u32.to_le_bytes());
    b.extend([2, 8, 7, 9]);
    for text in ["☀", "hello"] {
        b.extend((text.len() as u32).to_le_bytes());
        b.extend(text.as_bytes());
    }
    b.extend(1u32.to_le_bytes());
    b.extend(3u32.to_le_bytes());
    b.extend(9u32.to_le_bytes());
    b.extend([255, 2]);
    for text in ["é", "id"] {
        b.extend((text.len() as u32).to_le_bytes());
        b.extend(text.as_bytes());
    }
    b.extend(1u32.to_le_bytes());
    b.extend(4u32.to_le_bytes());
    let t = decode_dialog_tail(&b).unwrap();
    assert!(t.dialogs[0].commanded && t.dialogs[0].open && t.dialogs[0].actions[0].enabled);
    for i in 0..b.len() {
        assert!(decode_dialog_tail_prefix(&b[..i]).is_none());
    }
    for i in [0, 4, 20, 24, 27, 36, 50, b.len() - 8] {
        let mut m = b.clone();
        m[i..i + 4].fill(255);
        assert!(decode_dialog_tail(&m).is_none());
    }
    b.push(5);
    assert!(decode_dialog_tail(&b).is_none());
    assert_eq!(decode_dialog_tail_prefix(&b), Some((t, b.len() - 1)));
}
