// Test-only, injected into the disposable adapter build. The generated
// bindings call hit() immediately after the K ABI returns.
use std::cell::Cell;
use std::io::Write;
use std::sync::{Mutex, OnceLock};
thread_local! { static CALLS: Cell<u64> = const { Cell::new(0) }; }
pub fn hit() {
    CALLS.with(|n| n.set(n.get() + 1));
}
fn checked<T>(body: impl FnOnce() -> T) -> Result<T, &'static str> {
    let before = CALLS.with(Cell::get);
    let result = body();
    if before == CALLS.with(Cell::get) {
        return Err("K skipped");
    }
    Ok(result)
}
pub fn entry<T>(name: &'static str, body: impl FnOnce() -> T) -> T {
    static FILE: OnceLock<Option<std::ffi::OsString>> = OnceLock::new();
    static SEEN: Mutex<Vec<&str>> = Mutex::new(Vec::new());
    let answer = checked(body).unwrap_or_else(|why| panic!("{why} in {name}"));
    if let Some(path) = FILE.get_or_init(|| std::env::var_os("OS_ENTRIES")) {
        let mut seen = SEEN.lock().unwrap();
        if !seen.contains(&name) {
            // Seed an immediate return carrying this invocation's answer.
            // This must fail even when the answer itself is correct.
            assert!(matches!(checked(|| &answer), Err("K skipped")));
            let mut file = std::fs::OpenOptions::new().append(true).open(path).unwrap();
            file.write_all(format!("{name}\n").as_bytes()).unwrap();
            seen.push(name);
        }
    }
    answer
}

// In the disposable adapter, perturb only a completed binding's result.
// A discarded call still increments CALLS, but cannot satisfy these probes.
thread_local! { static PERTURB: Cell<bool> = const { Cell::new(false) }; }
pub fn perturb() -> bool {
    PERTURB.with(Cell::get)
}
fn altered<T>(body: impl FnOnce() -> T) -> T {
    struct Reset;
    impl Drop for Reset {
        fn drop(&mut self) {
            PERTURB.with(|flag| flag.set(false));
        }
    }
    PERTURB.with(|flag| assert!(!flag.replace(true)));
    let _reset = Reset;
    body()
}
pub fn require_place() {
    let place = crate::time::Place::default();
    if altered(|| place.validate()).is_ok() {
        panic!("{}", "K answer ignored in Place::validate");
    }
}
pub fn require_wall() {
    let wall = crate::time::WallTime::default();
    if altered(|| wall.field("utcOffset")).is_some() {
        panic!("{}", "K answer ignored in WallTime::field");
    }
}
