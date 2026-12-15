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
