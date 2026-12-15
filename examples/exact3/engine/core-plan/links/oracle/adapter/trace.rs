// Disposable std build only. A generated binding marks its bit after
// the foreign call returns. A child cannot inherit a parent's events.
std::thread_local! {
    static REACHED: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
    static REQUIRED: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

fn mark(bit: u64) {
    REACHED.set(REACHED.get() | bit);
}

fn require(bit: u64) {
    REQUIRED.set(REQUIRED.get() | bit);
}

pub fn checked<T>(
    name: &str,
    required: u64,
    once: &std::sync::Once,
    body: impl FnOnce() -> T,
) -> T {
    // Isolate every invocation, including each binding of one template.
    let attempt = |call: &mut dyn FnMut() -> Option<T>| {
        let outer = REACHED.replace(0);
        let parent = REQUIRED.replace(required);
        let value = call();
        let needed = REQUIRED.replace(parent);
        let seen = REACHED.get();
        REACHED.set(outer | seen);
        if seen & needed != needed { Err("skipped K") } else { Ok(value) }
    };
    let prior = REACHED.get();
    once.call_once(|| {
        assert!(matches!(attempt(&mut || return None), Err("skipped K")));
        // Leave each individual call out while retaining its siblings.
        let mut remaining = required;
        while remaining != 0 {
            let bit = remaining & remaining.wrapping_neg();
            assert!(matches!(attempt(&mut || {
                mark(required ^ bit);
                None
            }), Err("skipped K")));
            remaining ^= bit;
        }
        // Negative controls must never count as real calls.
        if let Some(dir) = std::env::var_os("CP_AUDIT_DIR") {
            std::fs::write(std::path::Path::new(&dir).join(name), []).unwrap();
        }
    });
    REACHED.set(prior);
    let mut entry = Some(body);
    attempt(&mut || Some(entry.take().unwrap()()))
        .unwrap_or_else(|_| panic!("adapter {name} skipped K"))
        .unwrap()
}

// The component scope decision occurs even when there are no bindings.
// Require image policy and dispatch separately inside the callback.
pub fn binding<R>(
    body: impl Fn(&exact_plan::BindingsRow) -> R,
) -> impl Fn(&exact_plan::BindingsRow) -> R {
    move |b| {
        static ONCE: std::sync::Once = std::sync::Once::new();
        checked("binding", BINDING, &ONCE, || body(b))
    }
}
