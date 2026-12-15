#[test]
fn dt_harvest() {
    dt_bypass::check();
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
