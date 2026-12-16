// Separate probe binary only. This code never enters the integration build.
use std::cell::Cell;
thread_local! {
    static SKIP: Cell<bool>=const {Cell::new(false)};
    static POISON: Cell<bool>=const {Cell::new(false)};
    static COUNT: Cell<u32>=const {Cell::new(0)};
}
pub fn skipping() -> bool {
    SKIP.with(Cell::get)
}
fn observed(_entry: &str) -> bool {
    COUNT.with(|c| c.set(c.get() + 1));
    POISON.with(Cell::get)
}
pub fn test<T: std::fmt::Debug + Eq>(entry: &str, call: impl Fn() -> T) {
    let run = |skip: bool, poison: bool| {
        SKIP.with(|s| s.set(skip));
        POISON.with(|p| p.set(poison));
        COUNT.with(|c| c.set(0));
        let value = call();
        let calls = COUNT.with(Cell::get);
        (value, calls)
    };
    let (rust, none) = run(true, false);
    let (answer, calls) = run(false, false);
    assert_eq!(none, 0, "reference reached K: {entry}");
    assert!(calls > 0, "missing K return: {entry}");
    assert_eq!(answer, rust, "{entry}");
    // A correct answer with no binding call must fail. A result replaced
    // after the call must fail a dependency test on the disturbed output.
    let accepts =
        |result: &T, count: u32, altered: &T| count > 0 && result == &rust && altered != &rust;
    let (altered, calls2) = run(false, true);
    POISON.with(|p| p.set(false));
    assert!(
        calls2 > 0 && accepts(&answer, calls, &altered),
        "discarded K return: {entry}"
    );
    assert!(!accepts(&rust, none, &altered));
    let discard = |poison| {
        let (_, count) = run(false, poison);
        let (original, zero) = run(true, false);
        assert!(count > 0 && zero == 0);
        (original, count)
    };
    let (replaced, count) = discard(false);
    let (unchanged, _) = discard(true);
    assert!(!accepts(&replaced, count, &unchanged));
    SKIP.with(|s| s.set(false));
    eprintln!("R9 {entry} refused");
}
pub fn mock<T>(call: impl FnOnce() -> T) -> T {
    let old = std::env::var_os("PATH").unwrap();
    unsafe { std::env::set_var("PATH", std::env::var_os("SWIFT_MOCK").unwrap()) }
    let r = call();
    unsafe { std::env::set_var("PATH", old) }
    r
}
