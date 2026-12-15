// Count only completed ABI calls. Write one row per binding per thread,
// including libtest thread names. Avoid a filesystem open for every call.
struct OutputTrace {
    name: String,
    file: std::fs::File,
    calls: std::collections::BTreeMap<&'static str, u64>,
}
impl Drop for OutputTrace {
    fn drop(&mut self) {
        use std::io::Write;
        for (entry,count) in &self.calls {
            let row = format!("{}\t{}\t{}\n", self.name, entry, count);
            self.file.write_all(row.as_bytes()).expect("write K call counts");
        }
    }
}
fn output_observe(entry: &'static str) {
    thread_local! {
        static TRACE: std::cell::RefCell<Option<OutputTrace>> = std::cell::RefCell::new(
            std::env::var_os("WEB_OUTPUT_TRACE").map(|path| OutputTrace {
                name: std::thread::current().name().unwrap_or("-").to_owned(),
                file: std::fs::OpenOptions::new().create(true).append(true).open(path).unwrap(),
                calls: Default::default(),
            })
        );
    }
    TRACE.with(|state| {
        if let Some(trace) = state.borrow_mut().as_mut() {
            *trace.calls.entry(entry).or_default() += 1;
        }
    });
}
