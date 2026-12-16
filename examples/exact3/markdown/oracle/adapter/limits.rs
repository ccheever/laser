// Each foreign slice has an independent element count. Only pass lengths
// that fit, even for operations that could return before looking at the text.
fn initial_words(lengths: [usize; 4]) -> Option<u32> {
    let [s, arg, kinds, faces] = lengths;
    if lengths.into_iter().any(|n| n > u32::MAX as usize) {
        return None;
    }
    let estimate = 96 * s as u64 + 64 * (arg as u64 + kinds as u64 + faces as u64);
    Some(4096 + estimate.min(8192) as u32)
}
fn grow(words: u32, minimum: u32) -> Option<u32> {
    let next = minimum.max(words.saturating_mul(2));
    (next > words).then_some(next)
}

fn apply_carry(carry: u64) {
    let _ = u32::MAX + u32::try_from(carry).unwrap();
}
