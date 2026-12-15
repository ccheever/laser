fn lo_index_sample(seed: &mut u64, n: usize) -> (Units, Vec<LoKey<'static>>) {
    let mut draw = || {
        *seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        *seed ^ (*seed >> 31)
    };
    let mut units = lo_empty();
    let mut keys = Vec::new();
    let names = ["q", "r", "ss", "t", "u", "v", "w", "xx", "y", "z"];
    let paths = [
        "",
        "a",
        "a/b",
        "a/b/d",
        "a/c",
        "a/c/d",
        "a/b/d/e",
        "a-b",
        "a/b\0",
        "a?",
        "a!",
        "a/z!",
        "a/z",
        "aa",
        "a/bb",
        "a/b/b",
        "a/zz",
        "a0",
        ".",
        "owners.toml",
        "pieces.toml",
        "Cargo.toml",
        "Cargo.lock",
        "scripts/hourly",
        "loop/tables/units.toml",
        "loop/tables/units/a.toml",
        "loop/tables/other.toml",
        "copied",
        "copied/a.toml",
        "copied/a/b.toml",
        "copied/.toml",
        "copied/a.txt",
        "copied/",
        "copied/qq.toml!",
        "copied.toml",
        "b",
        "b/b",
        "b/b/",
        "b//",
        "xx",
        "é",
        "é/a",
        "a/🦀",
        "🦀",
        "/",
        "/x",
        "/y",
        "///x",
        "///y",
        "/",
        "a/",
        "a//b",
        "a/b/",
        "a/b//d",
        "a\0",
        "é/🦀",
        "!/!",
        "a/!",
        "!",
    ];
    for i in 0..n {
        let path = paths[draw() as usize % paths.len()];
        let owner = if i < names.len() && draw() % 3 != 0 {
            let name = names[i];
            if draw() % 2 == 0 {
                units.inputs.insert(name.into(), Default::default());
            }
            Some(name)
        } else {
            None
        };
        keys.push((path, owner));
    }
    (units, keys)
}

fn lo_index_reference<'a>(units: &Units, keys: &[LoKey<'a>]) -> Paths<'a> {
    let mut prefixes = Prefix::default();
    for &(name, owner) in keys {
        if owner.is_some() {
            prefixes.at(name).owner = owner;
        } else {
            prefixes.at(name).declared = true;
        }
    }
    let mut paths = Paths::default();
    prefixes.ranges(units, None, false, &mut paths);
    paths
}
