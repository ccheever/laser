pub fn reduction(
    count: usize,
    seed: u64,
    shape: &str,
    d: &str,
    rules: &str,
    html: &str,
    chrome: &str,
    actual: &str,
) -> String {
    text(
        128 + shape.len() + html.len() + chrome.len() + actual.len(),
        |dst| {
            k::lc_reduce_row(
                count as u64,
                seed,
                shape.as_bytes(),
                d.as_bytes(),
                rules.as_bytes(),
                html.as_bytes(),
                chrome.as_bytes(),
                actual.as_bytes(),
                dst,
            )
            .unwrap()
        },
    )
}
pub fn publish(binding: &str, rows: &str) -> String {
    text(256 + binding.len() + rows.len(), |dst| {
        k::lc_reduce_publish(binding.as_bytes(), rows.as_bytes(), dst).unwrap()
    })
}
pub fn measure(expected: &Frames, reading: Reading) -> Option<(Frames, Difference)> {
    let (tag, node, count, actual) = match reading {
        Reading::Frames(f) => (0, 0, 0, f),
        Reading::Fragments { node, count } => (1, node as u32, count as u32, vec![]),
        Reading::Refused(_) => (2, 0, 0, vec![]),
        Reading::Trapped(_) => (3, 0, 0, vec![]),
    };
    let mut result = [0; 8];
    let code = k::lc_ledger_from_reading(
        0,
        tag,
        node,
        count,
        false,
        &tape(expected),
        &tape(&actual),
        &[],
        &[],
        &[],
        &mut result,
        &mut [],
        &mut [],
    )
    .unwrap();
    assert!(code >= 0);
    difference_from_words(&result).map(|d| (actual, d))
}
