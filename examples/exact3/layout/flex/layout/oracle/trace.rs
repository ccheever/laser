// Open once per native test thread. Submit a whole record on every
// append so interleaving tests cannot split fields.
use std::cell::RefCell;
use std::collections::HashSet;
use std::fmt::Write as _;
use std::io::Write as _;
thread_local! {
    static SEEN: RefCell<HashSet<Vec<u64>>> = RefCell::new(HashSet::new());
    static LOG: RefCell<std::fs::File> = RefCell::new(std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(std::env::var_os("FX_TRACE").unwrap())
        .unwrap());
}
pub fn save(words: &[u64]) {
    if !SEEN.with(|seen| seen.borrow_mut().insert(words.to_vec())) {
        return;
    }
    let mut row = String::with_capacity(words.len() * 4 + 80);
    write!(
        row,
        "{}\t{}",
        std::thread::current().name().unwrap_or("-"),
        words[0]
    )
    .unwrap();
    for word in &words[1..] {
        write!(row, " {word}").unwrap();
    }
    row.push('\n');
    LOG.with(|f| f.borrow_mut().write_all(row.as_bytes()).unwrap());
}
