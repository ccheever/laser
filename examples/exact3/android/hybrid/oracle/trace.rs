pub fn words(v: &[u64]) -> Vec<u8> {
    v.iter().flat_map(|x| x.to_le_bytes()).collect()
}
pub fn emit(tag: u32, x: &[u8], y: &[u8]) {
    use std::io::Write;
    fn hex(v: &[u8]) -> String {
        if v.is_empty() {
            return "-".into();
        }
        v.iter().map(|x| format!("{x:02x}")).collect()
    }
    let Ok(path) = std::env::var("AH_TRACE") else {
        return;
    };
    let mut f = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .unwrap();
    let line = format!("{tag} {} {}\n", hex(x), hex(y));
    f.write_all(line.as_bytes()).unwrap();
}
