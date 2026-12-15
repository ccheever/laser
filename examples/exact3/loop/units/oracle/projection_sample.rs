fn lo_projection_reference(keys: &[LoKey<'_>]) -> (u64, Vec<usize>, Vec<usize>) {
    let mut checks = 0;
    let mut ordinary = Vec::new();
    let mut named = std::collections::BTreeMap::new();
    for (i, &(path, owner)) in keys.iter().enumerate() {
        if owner.is_none() && path == "." {
            continue;
        }
        checks += path.split('/').count() as u64;
        if owner.is_none() && crate::hourly::timings::is_data(path) {
            named.entry(path).or_insert(i);
        } else {
            ordinary.push(i);
        }
    }
    (checks, ordinary, named.into_values().collect())
}

fn lo_projection_sample(seed: &mut u64, n: usize) -> Vec<LoKey<'static>> {
    let names = [
        "",
        "a",
        "a/b",
        "a/.",
        "a//",
        "/a/",
        "a-b",
        ".",
        "./",
        "é/δ",
        "loop/tables/recorded.jsonl",
        "loop/tables/replay-ceilings.toml",
        "loop/src/hourly/recorded.jsonl",
        "loop/src/hourly/replay-ceilings.toml",
        "loop/tables/recorded.jsonl/",
        "loop/tables/Recorded.jsonl",
    ];
    let mut cases = Vec::new();
    for _ in 0..n {
        *seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        cases.push((
            names[(*seed >> 32) as usize % names.len()],
            (*seed >> 62 == 0).then_some("package"),
        ));
    }
    cases
}
