#[path = "adapter/capacity.rs"]
mod capacity;
use capacity::*;
fn main() {
    let max = u32::MAX as usize;
    for n in [1, 512, max / 2, max / 2 + 1, max - 1, max] {
        assert_eq!(grow(n) as u64, (2 * n as u64).min(max as u64));
        for h in [1, 3] {
            if n >= h {
                assert_eq!(
                    records(n, h) as u64,
                    (2 * n as u64 - h as u64).min(max as u64)
                );
            }
        }
    }
}
