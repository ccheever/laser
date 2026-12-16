// The caller owns valid Rust strings. Lend complete UTF-8 scalars.
// All nonempty URLs longer than "/" share the same initial URL class.
pub(super) fn origin_prefix(text: &str, capacity: u32) -> &str {
    assert!(capacity >= 8);
    &text[..text.floor_char_boundary(capacity as usize)]
}

// Preserve the first difference for K's action and canonical URL tests.
// Skip a prefix only after K compares the two complete windows equal.
pub(super) fn origin_pair<'a, 'b>(
    mut a: &'a str,
    mut b: &'b str,
    capacity: u32,
) -> (&'a [u8], &'b [u8]) {
    while a.len().max(b.len()) > capacity as usize {
        let x = origin_prefix(a, capacity).as_bytes();
        let y = origin_prefix(b, capacity).as_bytes();
        if k::ce_act_by_name(true, true, x, y).unwrap() != 2 {
            return (x, y);
        }
        a = &a[x.len()..];
        b = &b[y.len()..];
    }
    (a.as_bytes(), b.as_bytes())
}
