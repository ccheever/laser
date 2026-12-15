fn lo_path_record(
    word: &str,
    mut resolve: impl FnMut(Option<&Path>) -> Option<PathBuf>,
    mut read: impl FnMut(&str) -> bool,
) -> Option<PathBuf> {
    use std::io::Write;
    use std::os::unix::ffi::OsStrExt;
    let mut queries = vec![];
    let mut reads = vec![];
    let bytes = |p: &Path| p.as_os_str().as_bytes().to_vec();
    let result = lo_stock_path(
        word,
        |arg| {
            let p = resolve(arg);
            queries.push((arg.map(bytes), p.as_deref().map(bytes)));
            p
        },
        |name| {
            let ok = read(name);
            reads.push((name.to_owned(), ok));
            ok
        },
    );
    if let Some(path) = std::env::var_os("LOOP_COVERED_OBSERVATIONS") {
        let row = (word, queries, reads, result.as_deref().map(bytes));
        let mut f = std::fs::OpenOptions::new()
            .append(true)
            .create(true)
            .open(path)
            .unwrap();
        writeln!(f, "{}", serde_json::to_string(&row).unwrap()).unwrap();
    }
    result
}

#[test]
fn lo_covered_cases() {
    for (word, root, target, fail) in lo_path_samples() {
        let mut n = 0;
        lo_path_record(
            &word,
            |arg| {
                if arg.is_none() {
                    root.clone()
                } else {
                    target.clone()
                }
            },
            |_| {
                n += 1;
                n != fail
            },
        );
    }
}
