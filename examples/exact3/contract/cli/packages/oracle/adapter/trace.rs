// Integration-only attribution. Record completed reads by test thread.
pub(crate) fn record(kind: &str, count: usize) {
    use std::io::Write;
    let Some(dir) = std::env::var_os("CLI_PACKAGE_TRACE") else {
        return;
    };
    let thread = std::thread::current();
    let Some(name) = thread.name() else { return };
    if ["packages::", "package_designs::", "package_icons::"]
        .iter()
        .any(|p| name.starts_with(p))
    {
        let path = std::path::Path::new(&dir).join(name);
        let mut file = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)
            .unwrap();
        writeln!(file, "{kind} {count}").unwrap();
    }
}
