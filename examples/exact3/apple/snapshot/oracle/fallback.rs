// Test-only fault. The selected entry has actually run K. While testing
// dependence on its poisoned return, substitute the unmodified driver's
// complete answer instead. This also covers calls with mutable output slices.
fn substitute_stock(name:&str) {
    if std::env::var("SHOT_REPLACE").as_deref()!=Ok(name) { return; }
    if let Some(path)=std::env::var_os("SHOT_FALLBACK") {
        use std::io::Write;
        let answer=std::fs::read(path).unwrap();
        std::io::stdout().write_all(&answer).unwrap();
        std::process::exit(0);
    }
}
