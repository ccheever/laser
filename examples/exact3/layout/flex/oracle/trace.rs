// One append per distinct call in each native test. Duplicate frequencies
// are exercised separately in unmodified end-to-end tests.
use std::cell::RefCell;
use std::collections::HashSet;
use std::io::Write;

thread_local! {
    // Each test process has one fixed trace path. Keep its append handle
    // for the thread instead of reopening it for every distinct row.
    static TRACE: RefCell<std::fs::File> = RefCell::new(
        std::fs::OpenOptions::new()
            .append(true)
            .open(std::env::var_os("FX_TRACE").unwrap())
            .unwrap()
    );
    static SEEN: RefCell<HashSet<Vec<u64>>> = RefCell::new(HashSet::new());
}

pub fn save(words: &[u64]) {
    if !SEEN.with(|set| set.borrow_mut().insert(words.to_vec())) {
        return;
    }
    let thread = std::thread::current();
    let args = words
        .iter()
        .map(u64::to_string)
        .collect::<Vec<_>>()
        .join(" ");
    let line = format!("{}\t{}\n", thread.name().unwrap_or("-"), args);
    TRACE.with(|file| file.borrow_mut().write_all(line.as_bytes()).unwrap());
}
