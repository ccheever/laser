// Built only into the fault-injection executable. Record a hit after
// the generated binding has actually called K and checked its status.
mod calls {
    use std::cell::{Cell, RefCell};
    use std::collections::BTreeMap;
    thread_local! {
        static ALTER: Cell<Option<&'static str>> = const { Cell::new(None) };
        static COUNTS: RefCell<BTreeMap<&'static str, usize>> = RefCell::default();
    }
    pub fn hit(name: &'static str) {
        COUNTS.with(|counts| *counts.borrow_mut().entry(name).or_default() += 1);
    }
    // Restrict a change to the selected adapter entry, including calls
    // through its helpers. Restore the caller's selection on every return.
    pub struct Scope(Option<&'static str>);
    pub fn enter(name: &str, symbol: &'static str) -> Scope {
        let saved = ALTER.get();
        if std::env::var("CHANGE_WAIT").as_deref() == Ok(name) {
            ALTER.set(Some(symbol));
        }
        Scope(saved)
    }
    impl Drop for Scope {
        fn drop(&mut self) {
            ALTER.set(self.0);
        }
    }
    pub fn change(symbol: &str) -> bool {
        ALTER.get() == Some(symbol)
    }
    pub fn discard(name: &str) -> bool {
        std::env::var("DROP_WAIT").as_deref() == Ok(name)
    }
    pub struct Record;
    impl Drop for Record {
        fn drop(&mut self) {
            let path = std::path::Path::new(env!("OUT_DIR")).join("calls.json");
            COUNTS.with(|counts| {
                std::fs::write(path, serde_json::to_vec(&*counts.borrow()).unwrap()).unwrap()
            });
        }
    }
    pub fn substitute(name: &str) -> bool {
        std::env::var("RUST_WAIT").is_ok_and(|s| s.split(',').any(|value| value == name))
    }
}
