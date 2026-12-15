// Included only in the separate capture driver. Each test runs on one
// named thread, including the frame callbacks, with no clock sampling.
fn capture(row: std::fmt::Arguments<'_>) {
    use std::io::Write;
    let mut file = std::fs::OpenOptions::new()
        .append(true)
        .create(true)
        .open(std::env::var_os("GM_TRACE").unwrap())
        .unwrap();
    let line = format!(
        "{} {row}\n",
        std::thread::current().name().unwrap_or("frame")
    );
    file.write_all(line.as_bytes()).unwrap();
}
