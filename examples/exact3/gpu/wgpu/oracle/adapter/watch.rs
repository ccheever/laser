// Append the first completion of each K operation on each named Rust test thread.
fn observed(op: &'static str) {
    use std::{cell::RefCell, collections::HashSet, fs::OpenOptions, io::Write};
    thread_local! {
        static SEEN: RefCell<HashSet<&'static str>> = RefCell::new(HashSet::new());
    }
    if SEEN.with(|s| s.borrow_mut().insert(op)) {
        if let (Some(path), Some(name)) =
            (std::env::var_os("WG_CALLS"), std::thread::current().name())
        {
            let mut out = OpenOptions::new()
                .create(true)
                .append(true)
                .open(path)
                .unwrap();
            out.write_all(format!("{name}\t{op}\n").as_bytes()).unwrap();
        }
    }
}

// A separate process per negative control. Refuse only the first call
// so that cleanup paths can still run normally on unwinding.
fn bypass(op: &str) -> bool {
    use std::sync::{
        OnceLock,
        atomic::{AtomicBool, Ordering},
    };
    static WANTED: OnceLock<String> = OnceLock::new();
    static TRIPPED: AtomicBool = AtomicBool::new(false);
    if WANTED.get_or_init(|| std::env::var("WG_BYPASS").unwrap_or_default()) == op
        && !TRIPPED.swap(true, Ordering::Relaxed)
    {
        eprintln!("WG_BYPASS {op}");
        return true;
    }
    false
}

// Only alter a successful K answer once, after the fallible ABI call.
// The driver must finish normally and expose the changed decision.
fn change_answer(op: &str) -> bool {
    use std::sync::{OnceLock, atomic::{AtomicBool, Ordering}};
    static WANTED: OnceLock<String> = OnceLock::new();
    static CHANGED: AtomicBool = AtomicBool::new(false);
    if WANTED.get_or_init(|| std::env::var("WG_CHANGE_ANSWER").unwrap_or_default()) == op
        && !CHANGED.swap(true, Ordering::Relaxed)
    {
        eprintln!("WG_CHANGED {op}");
        return true;
    }
    false
}
