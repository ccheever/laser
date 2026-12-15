
// Scratch-only observation after a successful generated wrapper call.
// Flush once at thread teardown, outside timed waits and worker locks.
struct InputTrace {
    id: std::thread::ThreadId,
    thread: String,
    calls: std::collections::BTreeSet<&'static str>,
}

impl Drop for InputTrace {
    fn drop(&mut self) {
        if let Some(dir) = std::env::var_os("INPUTS_CALL_LOG") {
            let path = std::path::PathBuf::from(dir)
                .join(format!("{:?}", self.id));
            let names = self.calls.iter().copied().collect::<Vec<_>>().join(" ");
            std::fs::write(path, format!("{}\n{}", self.thread, names)).unwrap();
        }
    }
}

pub fn record(name: &'static str) {
    thread_local! {
        static LOG: std::cell::RefCell<InputTrace> = std::cell::RefCell::new(InputTrace {
            id: std::thread::current().id(),
            thread: std::thread::current().name().unwrap_or("<host>").to_owned(),
            calls: Default::default(),
        });
    }
    LOG.with(|log| { log.borrow_mut().calls.insert(name); });
}
