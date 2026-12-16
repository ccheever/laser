use std::panic::{catch_unwind, AssertUnwindSafe};
struct Table {
    interns: u64,
    stirred: bool,
}
const GRACE: u64 = 1024;
impl Table {
    // STOCK_TICK
}
fn main() {
    let checked = env!("KS_OVERFLOW_CHECKS") == "yes";
    let mut compared = 0;
    for n in [0, 1023, u64::MAX - 1, u64::MAX] {
        let mut table = Table {
            interns: n,
            stirred: false,
        };
        let panic = catch_unwind(AssertUnwindSafe(|| table.tick())).is_err();
        let mut k = [0u64; 14];
        k[0] = n;
        k[13] = checked as u64;
        let result = laser_style::ks_wide_table(0, 1, &mut k);
        assert_eq!(panic, result.is_err());
        assert_eq!((table.interns, table.stirred), (k[0], k[3] != 0));
        assert_eq!(panic, checked && n == u64::MAX);
        compared += 1;
    }
    println!("{compared}");
}
