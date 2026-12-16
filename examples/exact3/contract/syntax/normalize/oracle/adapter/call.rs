const MAX_LOAN: usize = u32::MAX as usize;

fn capacity_error() -> SyntaxError {
    SyntaxError {
        id: "syntax-normalization-capacity",
        message: "normalization exceeds available document storage".into(),
        span: Span::default(),
    }
}

fn loan(n: usize, scale: usize, ceiling: usize) -> usize {
    n.saturating_mul(scale).min(ceiling)
}

fn grow(n: usize, ceiling: usize) -> Result<usize, SyntaxError> {
    let next = loan(n, 2, ceiling);
    if next > n {
        Ok(next)
    } else {
        Err(capacity_error())
    }
}

fn backing<T: Default + Clone>(n: usize) -> Result<Vec<T>, SyntaxError> {
    let mut buffer = Vec::new();
    buffer.try_reserve_exact(n).map_err(|_| capacity_error())?;
    buffer.resize(n, T::default());
    Ok(buffer)
}

fn input_fits(rows: u32, ranges: u32, words: usize, edges: usize, bytes: usize) -> bool {
    rows <= u32::MAX / 4
        && ranges <= u32::MAX / 2
        && words <= MAX_LOAN
        && edges <= MAX_LOAN
        && bytes <= MAX_LOAN
}

fn invoke(w: &Input) -> Result<(Output, [u32; 8]), SyntaxError> {
    invoke_with_limit(w, MAX_LOAN)
}

fn invoke_with_limit(w: &Input, ceiling: usize) -> Result<(Output, [u32; 8]), SyntaxError> {
    if !input_fits(w.nr, w.np, w.words.len(), w.items.len(), w.bytes.len()) {
        return Err(capacity_error());
    }
    let src = w.document();
    // Bound the starting estimate, then grow every loan up to its own
    // ABI maximum. Saturating the scratch estimate does not reject a file.
    let mut n = (w.ops.len() + w.items.len() + w.words.len() + w.bytes.len() + 256)
        .min(1 << 20)
        .min(ceiling);
    loop {
        let mut d = Output {
            rows: backing(loan(n, 4, ceiling))?,
            cells: backing(n)?,
            ranges: backing(loan(n, 2, ceiling))?,
            edges: backing(n)?,
            bytes: backing(n)?,
        };
        let mut stats = [0; 8];
        let status = norm_ffi::cs_normalize_merged(
            w.nr - 1,
            &src.rows,
            &src.cells,
            &src.ranges,
            &src.edges,
            &src.bytes,
            &mut backing(loan(n, 10, ceiling))?,
            &mut d.rows,
            &mut d.cells,
            &mut d.ranges,
            &mut backing(n)?,
            &mut d.edges,
            &mut d.bytes,
            &mut stats,
        )
        .unwrap();
        if status == 2 {
            n = grow(n, ceiling)?;
            continue;
        }
        assert_eq!(status, u32::from(stats[6] != u32::MAX));
        d.rows.truncate(4 * stats[0] as usize);
        d.cells.truncate(stats[1] as usize);
        d.ranges.truncate(2 * stats[2] as usize);
        d.edges.truncate(stats[3] as usize);
        d.bytes.truncate(stats[4] as usize);
        return Ok((d, stats));
    }
}
