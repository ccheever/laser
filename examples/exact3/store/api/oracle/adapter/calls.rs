extern "C" {
    fn audit_arm(name: *const u8);
    fn audit_fired() -> std::ffi::c_int;
    fn audit_hits(name: *const u8) -> u64;
}

// Returning the original answer without calling K must fail even when every
// byte matches. Exercise that negative control for each operation we probe.
fn observed<T: std::fmt::Debug + PartialEq>(
    symbol: &'static str,
    expected: &T,
    call: impl FnOnce() -> T,
) -> bool {
    let count = || unsafe { audit_hits(symbol.as_ptr()) };
    let before = count();
    assert_ne!(before, u64::MAX, "unknown entry {symbol}");
    let actual = call();
    assert_eq!(&actual, expected, "{symbol}");
    count() > before
}

fn probe_number() -> usize {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static NEXT: AtomicUsize = AtomicUsize::new(1);
    NEXT.fetch_add(1, Ordering::Relaxed)
}

macro_rules! probe {
    ($entry:ident, $reference:expr, $adapter:expr) => {{
        let symbol = concat!(stringify!($entry), "\0");
        let answer = $reference;
        let index = probe_number();
        if std::env::args()
            .nth(1)
            .map(|arg| arg.parse::<usize>().unwrap())
            == Some(index)
        {
            unsafe { audit_arm(symbol.as_ptr()) };
            let changed = $adapter;
            assert_eq!(
                unsafe { audit_fired() },
                1,
                "no fault injected at {}",
                stringify!($entry)
            );
            assert_ne!(changed, answer, "adapter ignored {}", stringify!($entry));
            println!("changed {index} {}", stringify!($entry));
            std::process::exit(0);
        }
        assert!(!observed(symbol, &answer, || answer.clone()));
        assert!(
            observed(symbol, &answer, || $adapter),
            "adapter skipped {}",
            stringify!($entry)
        );
        println!("checked {} bypass-refused", stringify!($entry));
    }};
}

struct Generator(u64);
impl Generator {
    fn next(&mut self) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 as usize
    }
    fn pick<T: Copy>(&mut self, values: &[T]) -> T {
        values[self.next() % values.len()]
    }
}
