// Compiled *inside* the source module in the private oracle only. The
// public constructor does not let a test set counters near u64::MAX.
pub fn exhaustion() {
    fn push(out: &mut Vec<u8>, words: &[u64]) {
        for word in words {
            out.extend(word.to_le_bytes());
        }
    }
    let mut out = Vec::new();
    let mut count = 0;
    for (sticky, left, rev) in [
        (0, 0, 0),
        (0, u64::MAX, 0),
        (0, u64::MAX - 1, 0),
        (0, u64::MAX - 3, 0),
        (1, u64::MAX - 2, 0),
        (1, 0, u64::MAX),
        (1, 0, u64::MAX - 1),
        (1, u64::MAX - 1, u64::MAX),
    ] {
        let mut w = Window2D::new(8, 8, sticky, sticky).unwrap();
        push(&mut out, &[sticky as u64]);
        for (i, (r0, r1, c0, c1)) in [
            (2, 5, 2, 5),
            (1, 4, 0, 4),
            (2, 5, 2, 5),
            (1, 4, 0, 4),
            // Shrink to the intersection. Sparse retries can now succeed
            // without a fresh ID and must report the actual departures.
            (2, 4, 2, 4),
            (6, 8, 7, 8),
            (0, 0, 0, 0),
            (0, 0, 0, 0),
            (1, 2, 1, 2),
            (7, 9, 0, 0),
        ]
        .into_iter()
        .enumerate()
        {
            if i == 1 {
                if left != 0 {
                    w.next_id = left;
                }
                if rev != 0 {
                    w.version = rev;
                }
            }
            push(
                &mut out,
                &[
                    r0 as u64, r1 as u64, c0 as u64, c1 as u64, w.next_id, w.version,
                ],
            );
            let (status, entered, departed) = match w.scroll_step(r0..r1, c0..c1) {
                Ok(delta) => (0, delta.entered, delta.left),
                Err(CoreFault::ResourceExhausted) => (12, vec![], vec![]),
                Err(CoreFault::OutOfBounds) => (10, vec![], vec![]),
                Err(e) => panic!("{e:?}"),
            };
            let rows = w.visible_rows();
            let cols = w.visible_cols();
            push(
                &mut out,
                &[
                    status,
                    w.next_id,
                    w.version(),
                    rows.start as u64,
                    rows.end as u64,
                    cols.start as u64,
                    cols.end as u64,
                    w.realized_count() as u64,
                    entered.len() as u64,
                    departed.len() as u64,
                ],
            );
            for (p, id) in entered.iter().chain(&departed) {
                push(
                    &mut out,
                    &[(u64::from(p.row) << 32) | u64::from(p.col), id.0],
                );
            }
            let copy = w.clone();
            for row in 0..8 {
                for col in 0..8 {
                    if let Some(id) = copy.cell_id(CellCoord { row, col }) {
                        push(&mut out, &[(u64::from(row) << 32) | u64::from(col), id.0]);
                    }
                }
            }
            w = copy;
            count += 1;
        }
    }
    std::fs::write("exhaustion.bin", out).unwrap();
    println!("Rust exhaustion {count} steps");
}
