fn observe(src: &str, attr: &str) -> String {
    use std::io::Write;
    let err = contract::compile(src).err().unwrap();
    let mut out = std::fs::OpenOptions::new().append(true).create(true)
        .open(std::env::var("CE_CLEARANCE").unwrap()).unwrap();
    writeln!(out, "{}", serde_json::json!([src, attr, err.id, err.message, exact_schema::StyleId::SafeArea as u8])).unwrap();
    err.id
}
