
// The integration harness records the first successful ABI return per
// operation and test thread. The timing harness uses unmodified bindings.
fn observe(operation: &'static str) {
    use std::io::Write;
    std::thread_local! {
        static CALLS: std::cell::RefCell<Option<(std::fs::File,std::collections::BTreeSet<&'static str>)>> =
            std::cell::RefCell::new(std::env::var_os("CE_CALLS").map(|path|
                (std::fs::OpenOptions::new().append(true).create(true).open(path).unwrap(),Default::default())));
    }
    CALLS.with(|log| {
        if let Some((file,seen))=log.borrow_mut().as_mut() {
            if seen.insert(operation) {
                let thread=std::thread::current();
                let row=format!("{}\t{operation}\n",thread.name().unwrap_or("unnamed"));
                file.write_all(row.as_bytes()).unwrap();
            }
        }
    });
}

// Select at most one early-return fault per child test process. Record
// the hit separately. It must never count as a successful K call.
fn skip(op:&str)->bool {
    static SKIP:std::sync::OnceLock<Option<String>>=std::sync::OnceLock::new();
    if SKIP.get_or_init(||std::env::var("CE_SKIP_ENTRY").ok()).as_deref()!=Some(op){return false;}
    observe("skipped");
    true
}
