    let nodes = self.runtime.reorder().active_sibling_nodes();
    let values: Vec<_> = nodes
        .iter()
        .map(|&row| {
            self.runtime
                .reorder()
                .sibling_offset(row, &self.engine)
                .to_bits()
        })
        .collect();
    let mut out = vec![0; nodes.len() * 2 + 1];
    let count = k::ah_gesture_offsets(
        &nodes,
        &values,
        self.runtime.reorder().is_active(),
        self.engine.settle_time().is_some(),
        &mut out,
    )
    .unwrap();
    assert_ne!(count, 0);
    out[..count as usize]
        .iter()
        .copied()
        .map(f64::from_bits)
        .collect()
