// One root with all other live slots below it. Use the same preorder
// the Rust walk gives the initially numbered rows (slot + 1).
fn audit_limits() -> usize {
    let mut checked = 0;
    for n in [4096usize, 4097, 65535, 65536, 65537] {
        let mut nodes = vec![0; 6 * n];
        for (slot, row) in nodes.chunks_exact_mut(6).enumerate() {
            row[0] = slot as u64;
        }
        nodes[4] = n as u64 - 1;
        let children = (1..n as u64).collect::<Vec<_>>();
        let mut order = vec![0; 3 * n];
        let code = k::ce_project(&nodes, &children, &[0], false, &mut order).unwrap();
        assert_eq!(code, if n <= 64 * 1024 { 0 } else { 2 }, "walk {n}");
        if code == 0 {
            for (i, row) in order.chunks_exact(3).enumerate() {
                assert_eq!(row, [i as u32, i as u32 + 1, 0], "walk {n} slot {i}");
            }
        }
        checked += 1;
    }
    for n in [0, 1, 2, 257, 20_000, 40_000, 65_536, 80_000] {
        let updates = (0..n).rev().collect::<Vec<u32>>();
        let mut want = (0..n).collect::<Vec<u32>>();
        want.sort_unstable_by_key(|&i| updates[i as usize]);
        let mut order = vec![u32::MAX; want.len()];
        assert_eq!(
            k::ce_projection_change(&updates, &[], &[], &[], 0, &mut order).unwrap(),
            0
        );
        assert_eq!(order, want, "reverse {n}");
        checked += 1;
    }
    checked
}
