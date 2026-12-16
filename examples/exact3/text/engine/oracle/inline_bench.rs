// Identical edge stream for the bounded stack and complete Items comparisons.
// Reuse each index at several generations. Every innermost close is empty.
pub fn edges() -> Vec<(bool, u32, u32, bool)> {
    let mut stream = Vec::new();
    for block in 0..64 {
        for level in 0..32 {
            stream.push((true, level % 8, level / 8, (block + level) % 5 != 0));
        }
        for level in (0..32).rev() {
            stream.push((false, level % 8, level / 8, false));
        }
    }
    stream
}
