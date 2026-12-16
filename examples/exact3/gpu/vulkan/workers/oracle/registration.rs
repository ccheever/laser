// The same caller runs against both Launch implementations. Observe the
// next registration too, including when the preceding addition unwound.
#[test]
fn registration_limits() {
    use std::panic::{catch_unwind, AssertUnwindSafe};
    let cx = context(false);
    let mut cases = 0;
    for prefix in [0usize, 1, 7, 15, 16] {
        for more in [
            0, 1, 15, 16, 17, 0x7fff_ffff, 0x8000_0000, u32::MAX as usize,
            (1u64 << 32) as usize, usize::MAX - 15, usize::MAX - 1, usize::MAX,
        ] {
            let mut launch = warm::Launch::<()>::open(&cx).unwrap();
            take();
            launch.registered(&cx, [prefix], true);
            let before = take();
            let result = catch_unwind(AssertUnwindSafe(|| {
                launch.registered(&cx, [more], true);
            }));
            let panic = result.err().map(|e| {
                e.downcast_ref::<&str>().copied()
                    .or_else(|| e.downcast_ref::<String>().map(String::as_str))
                    .unwrap().to_string()
            });
            let effects = take();
            let mut remaining = Vec::new();
            for _ in 0..16 {
                launch.registered(&cx, [1], true);
                remaining.push(take());
            }
            println!("REG {prefix} {more} {before:?} {panic:?} {effects:?} {remaining:?}");
            cases += 1;
        }
    }
    println!("registrations {cases}");
}
