#[test]
fn ah_node_set_owner() {
    let mut live = crate::ah_loan::Live::new();
    live.publish(&[0, 7, u32::MAX], &[1, 2, 3]);
    assert!(live.contains(0));
    assert!(!live.contains(7));
    assert!(live.contains(u32::MAX));
    let (union, old) = crate::ah_loan::node_index(&live, &[7, 7, 0]);
    assert_eq!(union, [0, 7, u32::MAX]);
    assert_eq!(old, [0, u32::MAX]);
    live.clear();
    assert!(!live.contains(u32::MAX));
}

#[test]
fn ah_window_prefix() {
    let mut data = vec![0u8; 65537];
    data[..4].copy_from_slice(&crate::vectors::VECTOR_TAIL_MAGIC.to_le_bytes());
    data[4] = 1;
    let tail = crate::vectors::decode_vector_tail(&data).expect("prefix with following bytes");
    assert!(tail.whole && tail.removals.is_empty() && tail.upserts.is_empty());
}
