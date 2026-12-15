// Test instrumentation for the disposable std build. Only the generated
// binding, immediately after the ABI call returns, can mark a symbol.
std::thread_local! {
    static REACHED: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

fn mark(bit: u64) {
    REACHED.set(REACHED.get() | bit);
}

pub fn checked<T>(
    name: &str,
    bit: u64,
    once: &std::sync::Once,
    body: impl FnOnce() -> T,
) -> T {
    // An Option lets us seed a return before any call for any result
    // type. A bypass must fail even if Rust could return the right value.
    let attempt = |call: &mut dyn FnMut() -> Option<T>| {
        let outer = REACHED.replace(0);
        let value = call();
        let seen = REACHED.get();
        REACHED.set(outer | seen);
        if seen & bit == 0 { Err("skipped K") } else { Ok(value) }
    };
    once.call_once(|| {
        assert!(matches!(attempt(&mut || return None), Err("skipped K")));
        if let Some(dir) = std::env::var_os("CP_AUDIT_DIR") {
            std::fs::write(std::path::Path::new(&dir).join(name), []).unwrap();
        }
    });
    let mut entry = Some(body);
    attempt(&mut || Some(entry.take().unwrap()()))
        .unwrap_or_else(|_| panic!("adapter {name} skipped K"))
        .unwrap()
}
