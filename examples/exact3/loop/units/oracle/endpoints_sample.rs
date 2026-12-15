fn lo_event_sample(seed: &mut u64, n: usize) -> (Units, Paths<'static>, Range<usize>) {
    let mut draw = || {
        *seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        *seed ^ (*seed >> 31)
    };
    let mut units = lo_empty();
    let mut paths = Paths::default();
    let all = if draw() % 6 == 0 { 0..0 } else { 0..4 };
    if !all.is_empty() {
        paths.names = vec!["a", "a/b", "a/c", "é"];
        paths.owners.insert("pkg", vec![0..1, 2..4]);
        paths.owners.insert("other", vec![1..2]);
    }
    for (name, span) in [
        ("a", 0..3),
        ("a/b", 1..2),
        ("a/c", 2..3),
        ("é", 3..4),
        ("x", 3..3),
        ("..", 1..2),
        (".x", 1..2),
        ("x.", 0..1),
    ] {
        paths
            .prefixes
            .insert(name, if all.is_empty() { 0..0 } else { span });
    }
    for path in [
        "loop/tables/recorded.jsonl",
        "loop/tables/replay-ceilings.toml",
        "loop/src/hourly/recorded.jsonl",
        "loop/src/hourly/replay-ceilings.toml",
    ] {
        let at = paths.names.len();
        paths.prefixes.insert(path, at..at + 1);
        paths.names.push(path);
    }
    let mut names: Vec<_> = paths.prefixes.keys().copied().collect();
    names.sort();
    names.extend([".", ".", "."]);
    for _ in 0..n {
        let mut u = super::Unit {
            gate: match draw() % 6 {
                0 => None,
                1 => Some(false),
                _ => Some(true),
            },
            package: match draw() % 5 {
                0 => None,
                1 => Some("missing".into()),
                2 => Some("other".into()),
                _ => Some("pkg".into()),
            },
            ..Default::default()
        };
        for _ in 0..draw() % 9 {
            u.paths.push(names[draw() as usize % names.len()].into());
        }
        units.units.push(u);
    }
    (units, paths, all)
}
