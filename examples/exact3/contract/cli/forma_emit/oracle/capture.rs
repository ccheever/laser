pub fn save(name: &str, rows: Vec<(&str, Vec<u8>, String)>) {
    let path = std::path::PathBuf::from(std::env::var_os("FE_CAPTURE").unwrap());
    let bytes = serde_json::to_vec(&rows).unwrap();
    std::fs::write(path.join(name), bytes).unwrap();
}
