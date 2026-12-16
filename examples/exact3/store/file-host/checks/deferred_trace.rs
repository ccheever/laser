// Descriptor exhaustion is the input. Open no trace files while the
// workload is running. Keep one first observation per binding as usual.
struct Observations(std::cell::RefCell<Vec<(std::path::PathBuf, String)>>);

impl Drop for Observations {
    fn drop(&mut self) {
        for (path, row) in self.0.get_mut().drain(..) {
            let mode = std::env::var("EXACT_DESCRIPTOR_LIMIT").unwrap_or_default();
            std::fs::write(path, format!("{mode}\n{row}")).expect("write observation after test teardown");
        }
    }
}

fn save(path: std::path::PathBuf, row: String) {
    thread_local! {
        static ROWS: Observations = const { Observations(std::cell::RefCell::new(Vec::new())) };
    }
    ROWS.with(|rows| rows.0.borrow_mut().push((path, row)));
}
