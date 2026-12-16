use exact_apple_tool::build::seed_patches::*;
use std::{collections::BTreeSet, fs};
mod wire;

fn emit(reg: &SeedRegistry, file: &str, source: &str, seed: Option<&str>, custom: bool) {
    let selection = seed.map_or(SeedSelection::All, SeedSelection::Only);
    let result = reg.apply_to_source(file, source, selection);
    let mut row = serde_json::json!([
        file,
        source,
        seed,
        result.is_err(),
        result.unwrap_or_else(|e| e.to_string())
    ]);
    if custom {
        row.as_array_mut()
            .unwrap()
            .push(serde_json::json!(wire::wire(reg).unwrap()));
    }
    println!("{row}");
}

fn main() {
    let reg = registry();
    let dir = exact_apple_tool::root().join("apple/swift");
    fs::write("registry.bin", wire::wire(&reg).unwrap()).unwrap();
    let clean = |name: &str| fs::read_to_string(dir.join(name)).unwrap();
    println!("{}", serde_json::json!(reg.files()));
    for file in reg.files() {
        emit(&reg, file, &clean(file), None, false);
    }
    for seed in &reg.retired_seeds {
        assert!(reg.contains_seed(seed));
        let files: BTreeSet<_> = reg
            .patches
            .iter()
            .filter(|p| p.seeds.contains(seed))
            .map(|p| &p.file)
            .collect();
        for file in files {
            emit(&reg, file, &clean(file), Some(seed), false);
        }
    }
    let head = clean("Head.swift");
    emit(&reg, "Applier.swift", "", Some("no-such-seed"), false);
    emit(
        &reg,
        "Head.swift",
        &head.replace("screen.sessions.first === self", "false"),
        Some("head-drops-title"),
        false,
    );
    emit(
        &reg,
        "Head.swift",
        &format!("{head}\n{head}"),
        Some("head-drops-title"),
        false,
    );
    for seed in ["", "x\n\r\t\0\u{1b}\\\"'🙂\u{301}", "\u{200d}\u{a0}"] {
        emit(&reg, "", "", Some(seed), false);
    }
    emit(&reg, "Other.swift", "unmodified", None, false);
    let patch = |find: &str, replace: &str, infra| SeedPatch {
        file: "β".into(),
        seeds: vec!["s".into(), "x\n".into()],
        infrastructure: infra,
        find: find.into(),
        replace: replace.into(),
    };
    let mut custom = SeedRegistry {
        schema_version: 9,
        retired_seeds: vec!["s".into(), "t".into()],
        patches: vec![patch("aa", "é", true), patch("éa", "", false)],
    };
    for source in ["", "aaa", "aaaa", "aa", "11111111111111111111111"] {
        for seed in [None, Some("s"), Some("t")] {
            emit(&custom, "β", source, seed, true);
        }
    }
    let mut rng = 42u32;
    for i in 0..48 {
        rng = rng.wrapping_mul(1664525).wrapping_add(1013904223);
        let a = ["", "a", "aa", "λ", "\n", "🍏"];
        let find = a[(rng as usize) % a.len()];
        let replace = a[(rng as usize / 17) % a.len()];
        custom.patches = vec![patch(find, replace, false)];
        emit(&custom, "β", &find.repeat(i % 14), None, true);
    }
}
