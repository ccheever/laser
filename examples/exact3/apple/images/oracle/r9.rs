// Only compiled in the two disposable control trees. Activate one entry
// in one test thread. Nested helper calls retain the enclosing target.
use std::cell::Cell;
thread_local! {static ACTIVE:Cell<bool>=const{Cell::new(false)};}
pub struct Scope(bool);
impl Drop for Scope {
    fn drop(&mut self) {
        if self.0 {
            ACTIVE.with(|v| v.set(false));
        }
    }
}
pub fn enter(name: &str) -> Scope {
    let active =
        std::env::var("AIM_CASE").as_deref() == Ok(name) && ACTIVE.with(|v| !v.replace(true));
    if active {
        eprintln!("R9 entry {name}");
        // An invalid protocol tag can be rejected inside extern "C".
        // Record that panic before the C boundary would abort the test.
        static INIT: std::sync::Once = std::sync::Once::new();
        INIT.call_once(|| {
            std::panic::set_hook(Box::new(|info| {
                eprintln!("R9 panic {info}");
                std::process::exit(86);
            }))
        });
        shadow(name);
    }
    Scope(active)
}
pub fn active() -> bool {
    ACTIVE.with(|v| v.get())
}
pub fn change(op: &str) -> bool {
    if !active() || std::env::var("AIM_CHANGE").as_deref() != Ok(op) {
        return false;
    }
    eprintln!("R9 changed {op}");
    true
}
