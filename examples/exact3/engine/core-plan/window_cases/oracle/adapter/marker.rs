
fn cp_window_cases_skip(entry: &'static str) -> bool {
    use std::cell::Cell;
    static SKIP: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    thread_local! {
        static SEEN: Cell<u16> = const { Cell::new(0) };
    }
    let bit = match entry {
        "launch" => 1,
        "window" => 2,
        "inspect" => 4,
        "charge" => 8,
        "lead" => 16,
        "feedback" => 32,
        "append" => 64,
        "delivery" => 128,
        "turn" => 256,
        "invalidate" => 512,
        _ => unreachable!(),
    };
    SEEN.with(|seen| {
        if seen.get() & bit == 0 {
            seen.set(seen.get() | bit);
            let thread = std::thread::current();
            let name = thread.name().unwrap_or_default();
            if name.starts_with("state::list::") || name.starts_with("eager_lists::") {
                use std::io::Write;
                writeln!(std::io::stderr().lock(), "\nCALL {name} {entry}").unwrap();
            }
        }
    });
    let skipped = SKIP.get_or_init(|| std::env::var("CP_WINDOW_SKIP").unwrap_or_default());
    if skipped == entry {
        eprintln!("BYPASS {entry}");
        return true;
    }
    false
}
