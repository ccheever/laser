// The binding counts workspace words and output bytes separately.
pub(crate) fn next_loan(n: usize) -> Option<usize> {
    let max = u32::MAX as usize;
    (n < max).then(|| n.saturating_mul(2).min(max))
}
