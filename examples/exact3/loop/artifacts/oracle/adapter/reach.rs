
// Observation belongs to the test build. A fixture can use many workers,
// so an unnamed call cannot be counted against a specific test.
#[cfg(test)]
fn artifact_reached(name:&'static str) {
    use std::io::Write;
    std::thread_local! {
        static SEEN:std::cell::RefCell<std::collections::BTreeSet<&'static str>>=Default::default();
    }
    if !SEEN.with(|s|s.borrow_mut().insert(name)) { return; }
    let Some(path)=std::env::var_os("ART_REACHED") else {return};
    let current=std::thread::current();
    let record=format!("{}\t{}\n",current.name().unwrap_or(""),name);
    std::fs::OpenOptions::new().append(true).create(true).open(path).unwrap().write_all(record.as_bytes()).unwrap();
}
