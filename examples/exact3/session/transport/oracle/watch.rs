pub mod watch {
    use std::cell::Cell;
    thread_local! {
        static ARMED: Cell<Option<&'static str>> = const { Cell::new(None) };
    }
    pub fn arm(name: &'static str) {
        ARMED.with(|slot| assert!(slot.replace(Some(name)).is_none()));
    }
    pub fn take(name: &str) -> bool {
        ARMED.with(|slot| {
            if slot.get() != Some(name) {
                return false;
            }
            slot.set(None);
            true
        })
    }
    pub fn fired() -> bool {
        ARMED.with(|slot| slot.get().is_none())
    }
}
