// Test instrumentation. Count only successful returns from generated FFI,
// never entry to a wrapper. Delegating wrappers can share the same counter.
thread_local! {
    static COUNTS: std::cell::Cell<[u64; 6]> = const { std::cell::Cell::new([0; 6]) };
}
fn completed(i: usize) {
    let mut counts = COUNTS.get();
    counts[i] += 1;
    COUNTS.set(counts);
}
pub struct Trace(usize, u64, &'static str);
pub fn observe(i: usize, name: &'static str) -> Trace {
    Trace(i, COUNTS.get()[i], name)
}
impl Drop for Trace {
    fn drop(&mut self) {
        let Self(i, before, name) = *self;
        let hit = COUNTS.get()[i] > before;
        static DIR: std::sync::OnceLock<Option<std::ffi::OsString>> = std::sync::OnceLock::new();
        if let Some(root) = DIR.get_or_init(|| std::env::var_os("PUBLISH_TRACE")) {
            let path = std::path::Path::new(root).join(if hit {
                name.to_owned()
            } else {
                format!("miss-{name}")
            });
            if !path.exists() {
                std::fs::File::create(path).expect("record K call");
            }
        }
    }
}
