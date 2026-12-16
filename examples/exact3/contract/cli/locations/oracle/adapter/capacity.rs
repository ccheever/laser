// Output loans use a u32 length, including the final partial doubling.
pub(crate) fn loc_capacity(request: usize) -> usize {
    request.min(u32::MAX as usize)
}

pub(crate) fn loc_grow(old: usize) -> usize {
    let next = loc_capacity(old.saturating_mul(2).max(1));
    assert!(next > old, "location output exceeds one ABI slice");
    next
}
