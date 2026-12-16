// Require a completed binding and the return of the adapter's result in
// the same call. An original reader or a failed transport vetoes that call
// even when a prior attempt completed or a nested entry also succeeded.
thread_local! {
    static COUNTS: std::cell::Cell<[u64; 6]> = const { std::cell::Cell::new([0; 6]) };
    static DISCARDS: std::cell::Cell<[u64; 6]> = const { std::cell::Cell::new([0; 6]) };
}
fn completed(i: usize) {
    let mut counts = COUNTS.get();
    counts[i] += 1;
    COUNTS.set(counts);
}
pub fn discard(i: usize) {
    let mut counts = DISCARDS.get();
    counts[i] += 1;
    DISCARDS.set(counts);
}
pub struct Trace(usize, u64, u64, &'static str, bool);
pub fn observe(i: usize, name: &'static str) -> Trace {
    Trace(i, COUNTS.get()[i], DISCARDS.get()[i], name, false)
}
impl Trace {
    pub fn answered<T>(mut self, answer: T) -> T {
        self.4 = true;
        answer
    }
    pub fn called(&self) -> bool {
        COUNTS.get()[self.0] > self.1
    }
}
impl Drop for Trace {
    fn drop(&mut self) {
        let Self(i, _, discarded, name, adopted) = *self;
        let hit = adopted && self.called() && DISCARDS.get()[i] == discarded;
        static DIR: std::sync::OnceLock<Option<std::ffi::OsString>> = std::sync::OnceLock::new();
        if let Some(root) = DIR.get_or_init(|| std::env::var_os("PUBLISH_TRACE")) {
            let path = std::path::Path::new(root).join(if hit {
                name.to_owned()
            } else {
                format!("miss-{name}")
            });
            if !path.exists() {
                std::fs::File::create(path).expect("record K answer");
            }
        }
    }
}
