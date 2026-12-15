
// Benchmark and stock differential builds do not include this code.
fn aw_observed(symbol: &'static str) {
    use std::cell::RefCell;
    use std::collections::HashSet;
    use std::io::Write;
    thread_local! {
        static SEEN:RefCell<HashSet<&'static str>>=RefCell::new(HashSet::new());
    }
    if !SEEN.with(|once|once.borrow_mut().insert(symbol)) {return;}
    let Some(path)=std::env::var_os("AW_TRACE") else {return};
    let current=std::thread::current();
    let name=current.name().unwrap_or("<unnamed>");
    let mut file=std::fs::OpenOptions::new().append(true).create(true).open(path).unwrap();
    file.write_all(format!("{name}\t{symbol}\n").as_bytes()).unwrap();
}
