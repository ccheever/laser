#[test]
fn dt_harvest() {
    dt_bypass::check();
    let mut random = crate::rng::Rng::new(0x651e);
    let mut strings = 0usize;
    for sample in ["", "a\u{0}\nβ😀\"💙\t", "abcdefghi", "😀🧪😀"] {
        for limit in 4..=12 {
            assert_eq!(crate::dt_lean_string::quote_in_chunks(sample,limit),contract::lean::string(sample));
        }
    }
    for _ in 0..1_000_000 {
        let mut s = String::new();
        for _ in 0..random.below(24) {
            let code = if random.chance(1, 2) { random.below(128) } else { random.below(0x110000) };
            s.push(char::from_u32(code as u32).unwrap_or('\u{fffd}'));
        }
        assert_eq!(crate::dt_lean_string::string(&s), contract::lean::string(&s), "{s:?}");
        strings += 1;
    }
    println!("DT_COUNT lean_strings {strings}");
    dt_property_fixtures();
    dt_corpus_fixtures();
    let output = std::path::PathBuf::from(std::env::var_os("DT_OUTPUT").unwrap());
    let data = state_path::dt_path_ref::vectors();
    std::fs::write(
        output.join("state_path.json"),
        serde_json::to_vec(&data).unwrap(),
    )
    .unwrap();
    let data = dt_census_ref::vectors();
    std::fs::write(
        output.join("census.json"),
        serde_json::to_vec(&data).unwrap(),
    )
    .unwrap();
    let data = dt_mirror_ref::vectors();
    std::fs::write(
        output.join("mirror.json"),
        serde_json::to_vec(&data).unwrap(),
    )
    .unwrap();
    let paths = state_path::dt_path_ref::generated();
    let counts = dt_census_ref::generated();
    let mirror = dt_mirror_ref::generated();
    println!("DT_COUNT mirror {mirror}");
    println!("DT_COUNT census {counts}");
    println!("DT_COUNT refusal_class {counts}");
    println!("DT_COUNT state_items {paths}");
    println!("DT_COUNT state_paths {paths}");
}
