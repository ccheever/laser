fn work_words(n: usize) -> Option<usize> {
    let count = n.checked_mul(10)?;
    u32::try_from(count).ok()?;
    Some(count)
}
fn invoke(w: &Input) -> (Output, [u32; 8]) {
    let src = w.document();
    let mut grow = 1usize;
    loop {
        let n = (w.ops.len() + w.items.len() + w.words.len() + w.bytes.len() + 256)
            .checked_mul(grow)
            .unwrap();
        let scratch = work_words(n).expect("normalization loan exceeds u32 length");
        let mut d = Output {
            rows: vec![0; 4 * n],
            cells: vec![0; n],
            ranges: vec![0; 2 * n],
            edges: vec![0; n],
            bytes: vec![0; n],
        };
        let mut stats = [0; 8];
        let status = norm_ffi::cs_normalize_merged(
            w.nr - 1,
            &src.rows,
            &src.cells,
            &src.ranges,
            &src.edges,
            &src.bytes,
            &mut vec![0; scratch],
            &mut d.rows,
            &mut d.cells,
            &mut d.ranges,
            &mut vec![0; n],
            &mut d.edges,
            &mut d.bytes,
            &mut stats,
        )
        .unwrap();
        if status == 2 {
            grow = grow.checked_mul(2).unwrap();
            continue;
        }
        assert_eq!(status, u32::from(stats[6] != u32::MAX));
        d.rows.truncate(4 * stats[0] as usize);
        d.cells.truncate(stats[1] as usize);
        d.ranges.truncate(2 * stats[2] as usize);
        d.edges.truncate(stats[3] as usize);
        d.bytes.truncate(stats[4] as usize);
        return (d, stats);
    }
}
