// The ABI accepts the entire u32 domain, including a final exclusive end.
// Optional indices reserve its last value for None.
#[inline]
pub(super) fn paint_index(value: usize) -> u32 {
    u32::try_from(value).expect("paint index exceeds the K binding")
}

#[inline]
pub(super) fn paint_optional(value: Option<usize>) -> u32 {
    match value {
        None => u32::MAX,
        Some(i) => {
            let index = paint_index(i);
            assert_ne!(index, u32::MAX, "paint index collides with absent row");
            index
        }
    }
}
