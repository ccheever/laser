fn token<'a>(p: &'a Plan, name: &str,
    run: fn(&[u8], &[u32], &[u8]) -> Result<u64, crate::styles::ffi::LaserError>
) -> Option<&'a str> {
    let mut pool = Vec::new();
    let mut rows = Vec::new();
    for row in p.theme.iter() {
        for id in [row.name, row.value, row.role] {
            rows.push(pool.len() as u32);
            pool.extend_from_slice(p.str(id).as_bytes());
            rows.push(pool.len() as u32);
        }
        rows.extend([u32::from(row.kind),row.slices.len]);
    }
    let span = run(&pool, &rows, name.as_bytes()).unwrap();
    if span == u64::from(u32::MAX) { return None }
    let (lo,hi) = (span as u32,(span>>32) as u32);
    // Use the original allocation so the returned loan belongs to Plan.
    for (row,r) in p.theme.iter().zip(rows.chunks_exact(8)) {
        if r[2] <= lo && hi <= r[3] {
            return Some(&p.str(row.value)[(lo-r[2]) as usize..(hi-r[2]) as usize]);
        }
    }
    panic!("unmapped span")
}
