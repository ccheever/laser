// Only linked in the observed scratch build. Each slot counts one generated
// C entry on this thread. Calls inside other wrappers cannot satisfy a probe.
extern "C" {
    fn loader_counter(slot: usize) -> u64;
    fn loader_rejected(site: *const u8);
}
fn checked<T>(slot: usize, early: Option<T>, run: impl FnOnce() -> T) -> Option<T> {
    let before = unsafe { loader_counter(slot) };
    let answer = early.unwrap_or_else(run);
    (unsafe { loader_counter(slot) } != before).then_some(answer)
}
pub fn probe<T: Copy>(
    once: &std::sync::Once,
    site: &'static str,
    slot: usize,
    run: impl FnOnce() -> T,
) -> T {
    let answer = checked(slot, None, run).expect(site);
    once.call_once(|| {
        // Seed an early return of the exact correct answer, with no K call.
        assert!(
            checked(slot, Some(answer), || unreachable!()).is_none(),
            "{site}"
        );
        unsafe { loader_rejected(site.as_ptr()) };
    });
    answer
}
#[macro_export]
macro_rules! observed {
    ($site:literal, $slot:literal, $func:ident, $($args:tt)*) => {{
        static ONCE: std::sync::Once = std::sync::Once::new();
        $crate::probe::probe(&ONCE, concat!($site, "\0"), $slot, || $func($($args)*))
    }};
}
