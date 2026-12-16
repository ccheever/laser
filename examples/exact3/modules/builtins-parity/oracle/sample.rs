// Compiled only into the comparison example. The first pass always
// compares the unmodified answer. On sampled inputs repeat just this
// operation and change one successful ABI return after K ran.
use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;

thread_local! {
    static ARMED: Cell<Option<&'static str>> = const { Cell::new(None) };
    static COUNTS: RefCell<BTreeMap<&'static str, usize>> = RefCell::default();
}

pub fn hit(name: &str) -> bool {
    ARMED.with(|slot| {
        if slot.get() != Some(name) {
            return false;
        }
        slot.set(None);
        true
    })
}

pub fn probe<T: PartialEq>(
    i: usize,
    label: &'static str,
    binding: &'static str,
    expected: &T,
    repeat: impl FnOnce() -> T,
) {
    if i % 257 != 0 {
        return;
    }
    ARMED.with(|slot| {
        assert_eq!(slot.replace(Some(binding)), None);
        let changed = repeat();
        assert!(
            slot.take().is_none(),
            "missing K call {binding} in {label} at {i}"
        );
        assert!(
            changed != *expected,
            "ignored K result {binding} in {label} at {i}"
        );
    });
    COUNTS.with(|counts| *counts.borrow_mut().entry(label).or_default() += 1);
}

pub fn report() {
    COUNTS.with(|counts| {
        for (label, n) in counts.borrow().iter() {
            println!("watch {label} {n}");
        }
    });
}
