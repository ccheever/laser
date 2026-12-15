#[cfg(test)]
fn record(group:&str, row:&[u64]) {
    use std::{fs::OpenOptions,io::Write};
    let path=std::path::PathBuf::from(std::env::var_os("PW_CAPTURE").unwrap()).join(group);
    let line=format!("{row:?}\n");
    OpenOptions::new().append(true).create(true).open(path).unwrap().write_all(line.as_bytes()).unwrap();
}
