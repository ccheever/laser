// Test-only attribution at the generated binding, outside the K workload.
fn observe(entry: &str) {
    use std::io::Write;
    let Some(path) = std::env::var_os("CLI_ANALYSIS_TRACE") else { return };
    let thread = std::thread::current();
    let test = thread.name().unwrap_or("anonymous");
    let mut file = std::fs::OpenOptions::new().append(true).create(true).open(path).unwrap();
    file.write_all(format!("{test}\t{entry}\n").as_bytes()).unwrap();
}
