fn lo_warning_sample(seed: &mut u64, n: usize) -> Vec<(String, String)> {
    let keys = [
        "", "a", "a/b", "a-b", "a", "b", "a\0", "é", "a/c", "🦀", "!", "é/",
    ];
    (0..n)
        .map(|i| {
            *seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            (
                keys[(*seed >> 32) as usize % keys.len()].into(),
                i.to_string(),
            )
        })
        .collect()
}
