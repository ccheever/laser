// Per-test observations. Test cases run serially in the instrumented copies.
fn graph_log(args: core::fmt::Arguments<'_>) {
    use std::io::Write;
    let Some(path) = std::env::var_os("GRAPH_LOG") else {
        return;
    };
    let mut file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .unwrap();
    writeln!(file, "{}\t{}", std::thread::current().name().unwrap(), args).unwrap();
}
fn graph_input(f: &Fragment) {
    graph_log(format_args!("insert {:?}", f));
}
