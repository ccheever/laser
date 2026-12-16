// Called only by the input collection pass. The scoring pass links pristine modules.
fn capture(record: &str) {
    use std::io::Write;
    let mut f = std::fs::OpenOptions::new()
        .append(true)
        .create(true)
        .open(std::env::var_os("GM_RECORDS").unwrap())
        .unwrap();
    f.write_all(&(record.len() as u32).to_le_bytes()).unwrap();
    f.write_all(record.as_bytes()).unwrap();
}
