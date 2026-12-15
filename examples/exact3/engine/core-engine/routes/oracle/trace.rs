pub(crate) fn routes_trace(line: String) {
    use std::io::Write;
    let case = std::thread::current();
    let mut file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(std::env::var("CE_ROUTES_TRACE").unwrap())
        .unwrap();
    writeln!(file, "{}\t{}", case.name().unwrap_or_default(), line).unwrap();
}
