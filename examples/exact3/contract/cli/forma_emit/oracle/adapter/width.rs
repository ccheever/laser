// An offset or count in five low-to-high 7-bit groups.
pub fn width(n: usize) -> String {
    let n = u32::try_from(n).unwrap();
    (0..5)
        .map(|i| ((n >> (7 * i)) as u8 & 127) as char)
        .collect()
}
