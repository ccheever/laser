// A byte loan has a u32 length. Repeat one less than the marker length
// so the K predicate sees matches that cross the end of a loan.
fn diagnostic_chunks(len: usize, limit: usize) -> impl Iterator<Item = std::ops::Range<usize>> {
    assert!((17..=u32::MAX as usize).contains(&limit));
    std::iter::successors(Some(0..len.min(limit)), move |previous| {
        if previous.end == len { return None; }
        let start = previous.end - 16;
        Some(start..start.saturating_add(limit).min(len))
    })
}
fn quarantine(bytes: &[u8], limit: usize) -> bool {
    diagnostic_chunks(bytes.len(), limit).any(|range| {
        gm_pacing_device::gm_pacing_quarantine(&bytes[range]).unwrap()
    })
}
