// Reject unrepresentable slices and counts before crossing the ABI.
fn size(n: usize) -> u32 {
    u32::try_from(n).expect("Markdown length or count exceeds u32")
}
fn initial_bytes(op: u32, lengths: [usize; 4]) -> u32 {
    let [s, arg, kinds, faces] = lengths.map(size);
    if op == 10 && s > 2048 {
        return 12;
    }
    let extra = u64::from(arg) + u64::from(kinds) + u64::from(faces);
    u32::try_from(4 * (8192 + 128 * u64::from(s) + 64 * extra))
        .expect("Markdown workspace exceeds u32")
}
fn grow(bytes: u32) -> u32 {
    bytes.checked_mul(2).expect("Markdown retry exceeds u32")
}
