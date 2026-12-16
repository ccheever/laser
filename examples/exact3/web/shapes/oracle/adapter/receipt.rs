use std::collections::BTreeSet;
thread_local! {
    static USED: std::cell::RefCell<BTreeSet<u32>> = Default::default();
    static CALLED: std::cell::RefCell<BTreeSet<u32>> = Default::default();
}
fn trace(op: u32, _: &str, bit: u8) {
    assert_eq!(bit, 128);
    USED.with(|used| used.borrow_mut().insert(op));
}
fn completed(op: u32) {
    CALLED.with(|ops| ops.borrow_mut().insert(op));
}
pub fn all_used(expected: &BTreeSet<u32>) -> bool {
    CALLED.with(|ops| assert_eq!(&*ops.borrow(), expected));
    USED.with(|ops| {
        let missing: Vec<_> = expected.difference(&*ops.borrow()).copied().collect();
        println!("{missing:?}");
        missing.is_empty()
    })
}
