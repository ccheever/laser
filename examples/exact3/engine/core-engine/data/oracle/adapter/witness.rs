// Test-only driver. Collect one successful binding return per method per test.
fn skip(name: &str) -> bool {
    static SKIP: std::sync::OnceLock<Option<String>> = std::sync::OnceLock::new();
    SKIP.get_or_init(||std::env::var("CE_DATA_SKIP").ok()).as_deref()==Some(name)
}
fn witnessed(name: &'static str) {
    use std::io::Write;
    thread_local! {
        static SEEN: std::cell::RefCell<std::collections::BTreeSet<&'static str>> = Default::default();
    }
    static TRACE: std::sync::OnceLock<Option<std::ffi::OsString>> = std::sync::OnceLock::new();
    let Some(path)=TRACE.get_or_init(||std::env::var_os("CE_DATA_TRACE")) else {return};
    if SEEN.with(|s|s.borrow_mut().insert(name)){
        let case=std::thread::current();
        let line=format!("{} {}\n", case.name().unwrap_or("-"), name);
        let mut file=std::fs::OpenOptions::new().create(true).append(true).open(path).unwrap();
        file.write_all(line.as_bytes()).unwrap();
    }
}
