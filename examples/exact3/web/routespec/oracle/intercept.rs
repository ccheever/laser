// Appended to the generated bindings only for the per-path skip test
// (check.py paths()). One test thread suppresses exactly one export: the
// suppressed export returns a fixed code without calling K or writing any
// output. Every adapter entry must reach the export it names (HIT) and
// its answer must depend on what K returned (a panic or a changed value).
thread_local! {
    static SKIP: std::cell::Cell<Option<(&'static str, i64)>> = const { std::cell::Cell::new(None) };
    static HIT: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

fn intercept(name: &str) -> Option<i64> {
    match SKIP.get() {
        Some((skip, code)) if skip == name => {
            HIT.set(true);
            Some(code)
        }
        _ => None,
    }
}

pub fn exercise<T: std::fmt::Debug>(entry: &str, export: &'static str, call: impl Fn() -> T) -> T {
    let value = call();
    let expected = format!("{value:?}");
    let mut refused = Vec::new();
    for code in [0, -99] {
        HIT.set(false);
        SKIP.set(Some((export, code)));
        let skipped = std::panic::catch_unwind(std::panic::AssertUnwindSafe(&call));
        SKIP.set(None);
        assert!(HIT.get(), "{entry} never called {export}");
        match skipped {
            Err(_) => refused.push(format!("{code}: panic")),
            Ok(v) if format!("{v:?}") != expected => refused.push(format!("{code}: changed")),
            Ok(_) => (),
        }
    }
    assert!(!refused.is_empty(), "{entry} gives the K answer when {export} is skipped");
    println!("refused skip {entry} {export} [{}]", refused.join(", "));
    value
}
