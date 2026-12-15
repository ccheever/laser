// Built only into the fault-injection executable. Record a hit after
// the generated binding has actually called K and checked its status.
mod calls {
    use std::cell::RefCell;
    use std::collections::BTreeMap;
    thread_local! {
        static COUNTS: RefCell<BTreeMap<&'static str, usize>> = RefCell::default();
    }
    pub fn hit(name: &'static str) {
        COUNTS.with(|counts| *counts.borrow_mut().entry(name).or_default() += 1);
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
        std::env::var("RUST_WAIT")
            .is_ok_and(|s| s.split(',').any(|value| value == name))
    }
}
