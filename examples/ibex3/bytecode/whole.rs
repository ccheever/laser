//! @ref LLP 0046.044.000#experiment — trusted, fixed control for the
//! Apple Arm64 benchmark only. No region input reaches the linker.
unsafe extern "C" {
    fn reference_solve(
        rows: *const u32,
        edges: *const u32,
        defs: *const u64,
        uses: *const u64,
        incoming: *mut u64,
        after: *mut u64,
        limit: u64,
        words: u64,
        edge_words: u64,
        ndefs: u64,
        nuses: u64,
        nin: u64,
        nafter: u64,
    ) -> u64;
}

pub fn solve(
    rows: &[u32],
    edges: &[u32],
    defs: &[u64],
    uses: &[u64],
    incoming: &mut [u64],
    after: &mut [u64],
    limit: u64,
) -> Result<u64, ()> {
    let lengths = [
        rows.len(),
        edges.len(),
        defs.len(),
        uses.len(),
        incoming.len(),
        after.len(),
    ];
    if lengths.iter().any(|&n| n > u32::MAX as usize) {
        return Err(());
    }
    let [n, e, d, u, i, a] = lengths.map(|v| v as u64);
    // The leaf checks extents, complete row and edge records, aligned
    // successor offsets and ordered handler ranges before traversal.
    // Slices stay live for this call, edits are disjoint and exclusive,
    // no pointer escapes. The five stack arguments occupy full u64 slots.
    Ok(unsafe {
        reference_solve(
            rows.as_ptr(),
            edges.as_ptr(),
            defs.as_ptr(),
            uses.as_ptr(),
            incoming.as_mut_ptr(),
            after.as_mut_ptr(),
            limit,
            n,
            e,
            d,
            u,
            i,
            a,
        )
    })
}
