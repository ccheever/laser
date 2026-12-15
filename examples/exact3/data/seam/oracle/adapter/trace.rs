// The integrated build counts a method only if an actual K ABI call
// succeeds on this thread between entry and return, including callees.
std::thread_local! {
    static CALLS: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

pub struct Trace(usize, u64);

pub fn watch(id: usize) -> Trace {
    Trace(id, CALLS.get())
}

fn returned() {
    CALLS.set(CALLS.get().wrapping_add(1));
}

impl Drop for Trace {
    fn drop(&mut self) {
        if self.1 == CALLS.get() { return; }
        if let Some(dir) = std::env::var_os("SEAM_TRACE") {
            let p = std::path::PathBuf::from(dir).join(self.0.to_string());
            if !p.exists() { std::fs::write(p, []).unwrap(); }
        }
    }
}
