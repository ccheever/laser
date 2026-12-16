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
        (value, seen & needed == needed)
    };
    let mut entry = Some(body);
    let (mut answer, allowed) = attempt(&mut || Some(entry.take().unwrap()()));
    assert!(allowed, "adapter {name} skipped K");
    let prior = REACHED.get();
    once.call_once(|| {
        assert!(!attempt(&mut || None).1);
        // Return the very same typed result without its K calls. Even a
        // correct value must be refused. Transfer it back without cloning
        // a handle, touching the caller's edits or repeating side effects.
        let (returned, accepted) = attempt(&mut || answer.take());
        assert!(!accepted && returned.is_some());
        answer = returned;
        let mut remaining = required;
        while remaining != 0 {
            let bit = remaining & remaining.wrapping_neg();
            assert!(!attempt(&mut || {
                mark(required ^ bit);
                None
            }).1);
            remaining ^= bit;
        }
        if let Some(dir) = std::env::var_os("CP_AUDIT_DIR") {
            std::fs::write(std::path::Path::new(&dir).join(name), []).unwrap();
        }
    });
    REACHED.set(prior);
    answer.unwrap()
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
