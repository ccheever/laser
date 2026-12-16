#[cfg(test)]
fn lo_replay_capture(row: serde_json::Value) {
    use std::io::Write;
    let path = std::env::var_os("REPLAY_LOG").unwrap();
    let mut file = std::fs::OpenOptions::new().create(true).append(true).open(path).unwrap();
    let mut line = serde_json::to_vec(&(std::thread::current().name(),row)).unwrap();
    line.push(b'\n');
    file.write_all(&line).unwrap();
}
