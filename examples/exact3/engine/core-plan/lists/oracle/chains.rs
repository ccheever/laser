// Cost and refusal probes for the exported, checked entry point.
include!("abi/lists.rs");
use std::time::Instant;

fn chain(n: u32, reverse: bool) -> Vec<u32> {
    let mut d = vec![0; 18];
    d[0] = n;
    for i in 0..n {
        let p = if reverse {
            if i + 1 == n {
                u32::MAX
            } else {
                i + 1
            }
        } else {
            i.wrapping_sub(1)
        };
        d.extend([0, u32::MAX, u32::MAX, u32::MAX, p, 0, 0, 0, 0, 0]);
    }
    d
}
fn main() {
    for n in [1000, 4000, 16000, 32000] {
        for reverse in [false, true] {
            let mut d = chain(n, reverse);
            let mut dst = [u32::MAX];
            let start = Instant::now();
            let result = cp_lists_query(&d, &[], 1, 0, 0, &mut dst);
            let nanos = start.elapsed().as_nanos();
            assert_eq!(result, Ok(1));
            assert_eq!(dst, [0]);
            println!("{n} {reverse} {nanos}");
            // Close the chain into a cycle, then point outside the table.
            let root = if reverse { n - 1 } else { 0 };
            d[22 + 10 * root as usize] = n - 1 - root;
            dst[0] = 123;
            assert_eq!(cp_lists_query(&d, &[], 1, 0, 0, &mut dst), Ok(0));
            assert_eq!(dst, [123]);
            d[22 + 10 * root as usize] = n;
            assert_eq!(cp_lists_query(&d, &[], 1, 0, 0, &mut dst), Ok(0));
            assert_eq!(dst, [123]);
        }
    }
}
