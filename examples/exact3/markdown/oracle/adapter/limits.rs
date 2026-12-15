// Slice lengths and directory indices count elements. In particular the
// workspace length counts words, even when its byte size exceeds 32 bits.
fn size(n: usize) -> u32 {
    u32::try_from(n).expect("Markdown slice length exceeds u32")
}
fn initial_words(op: u32, lengths: [usize; 4]) -> u32 {
    let [s, arg, kinds, faces] = lengths.map(size);
    if op == 10 && s > 2048 {
        return 3;
    }
    // A small initial loan lets K answer simple requests without a dense
    // parser allocation. K returns the required minimum if it needs more.
    let extra = u64::from(arg) + u64::from(kinds) + u64::from(faces);
    let estimate = 96 * u64::from(s) + 64 * extra;
    4096 + estimate.min(8192) as u32
}
fn grow(words: u32, minimum: u32) -> u32 {
    let next = minimum.max(words.saturating_mul(2));
    assert!(
        next > words,
        "Markdown exhausted the addressable word region"
    );
    next
}
