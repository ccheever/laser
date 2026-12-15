// Test-only driver. Collect one successful binding return per method per test.
fn witnessed(name: &'static str) {
    use std::io::Write;
    thread_local! {
        static SEEN: std::cell::RefCell<std::collections::BTreeSet<&'static str>> = Default::default();
    }
    let Some(path)=std::env::var_os("CE_DATA_TRACE") else {return};
    if SEEN.with(|s|s.borrow_mut().insert(name)){
        let case=std::thread::current();
        let line=format!("{} {}\n", case.name().unwrap_or("-"), name);
        let mut file=std::fs::OpenOptions::new().create(true).append(true).open(path).unwrap();
        file.write_all(line.as_bytes()).unwrap();
    }
}
