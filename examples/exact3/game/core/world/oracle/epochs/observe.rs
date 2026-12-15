// Test-only private access in the copied scratch module. Preserve the
// panic payload type, exact text and the epoch visible after each call.
pub fn observe_epoch() -> String {
    use std::fmt::Write;
    use std::panic::{catch_unwind, AssertUnwindSafe};

    let mut trace = String::new();
    for start in [0_u64, 1, (1 << 32) - 1, 1 << 63, u64::MAX - 2, u64::MAX - 1, u64::MAX] {
        let mut scratch = Scratches::default();
        scratch.epoch = start;
        for _ in 0..3 {
            let before = scratch.epoch;
            let outcome = catch_unwind(AssertUnwindSafe(|| scratch.begin()));
            let after = scratch.epoch;
            let detail = match outcome {
                Ok(()) => "-".to_owned(),
                Err(payload) => {
                    if let Some(text) = payload.downcast_ref::<String>() {
                        format!("s{text}")
                    } else {
                        format!("b{}", payload.downcast_ref::<&str>().unwrap())
                    }
                }
            };
            writeln!(trace, "{before} {after} {detail}").unwrap();
        }
    }
    trace
}
