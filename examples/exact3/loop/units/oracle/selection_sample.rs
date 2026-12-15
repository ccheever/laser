type LoSelectionCall = (u32, usize, usize, u64, Vec<u64>);

struct LoSelectionFixture {
    units: Vec<Unit>,
    paths: BTreeSet<String>,
    hits: BTreeMap<String, Vec<bool>>,
    owners: BTreeMap<String, String>,
    undeclared: BTreeSet<String>,
    reads: Vec<BTreeSet<String>>,
    dependencies: BTreeMap<String, Vec<String>>,
    all: bool,
}

fn lo_selection_sample(seed: &mut u64, index: usize) -> LoSelectionFixture {
    const PATHS: &[&str] = &[
        "a",
        "b",
        "b/c",
        "d",
        "é/α",
        "loop/tables/recorded.jsonl",
        "Cargo.lock",
        "scripts/queue",
        "loop/tables/units.toml",
        ".cargo/config",
        "Cargo.toml",
        "tools",
        "loop/src/hourly/replay-ceilings.toml",
        "rtl",
        "ab",
        "loop/tables/units/x.toml",
    ];
    const NAMES: &[&str] = &["A", "a", "a/b", "é", "ℵ", "aa"];
    let mut next = || {
        *seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        (*seed >> 32) as usize
    };
    let mut paths = BTreeSet::new();
    let mut owners = BTreeMap::new();
    let mut undeclared = BTreeSet::new();
    let mut reads = Vec::new();
    let mut hits = BTreeMap::new();
    let mut dependencies = BTreeMap::new();
    let mut units = Vec::new();
    let all = next() % 10 == 0;
    let n = next() % 7;
    for _ in 0..index % 7 {
        let path = PATHS[next() % PATHS.len()].to_owned();
        if next() % 3 != 0 {
            owners.insert(path.clone(), NAMES[next() % NAMES.len()].to_owned());
        }
        if next() % 5 == 0 {
            undeclared.insert(path.clone());
        }
        if next() % 3 == 0 {
            hits.insert(path.clone(), (0..n).map(|_| next() % 3 == 0).collect());
        }
        paths.insert(path);
    }
    // Timing data is matched exactly, so a dotted spelling is a source path.
    if index % 16 == 9 {
        paths.insert("./loop/tables/recorded.jsonl".to_owned());
    }
    for _ in 0..n {
        let gate = match next() % 3 {
            0 => None,
            1 => Some(false),
            _ => Some(true),
        };
        let package = (next() % 4 != 0).then(|| NAMES[next() % NAMES.len()].to_owned());
        if let Some(pkg) = &package {
            let names: BTreeSet<_> = NAMES
                .iter()
                .copied()
                .filter(|_| next() % 2 == 0)
                .map(str::to_owned)
                .collect();
            dependencies.insert(pkg.clone(), names.into_iter().collect());
        }
        units.push(Unit {
            gate,
            package,
            ..Default::default()
        });
        reads.push(paths.iter().filter(|_| next() % 6 == 0).cloned().collect());
    }
    LoSelectionFixture {
        units,
        paths,
        hits,
        owners,
        undeclared,
        reads,
        dependencies,
        all,
    }
}
