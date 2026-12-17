//! Independent expected results for the existing paired.c cases.
#![cfg_attr(bench, no_std)]

fn edit<const CALL: bool>(data: &mut [u64], cut: u64) -> u64 {
    if cut > data.len() as u64 {
        return 2;
    }
    let (left, right) = data.split_at_mut(cut as usize);
    #[cfg(bench)]
    if CALL {
        return through_call(left, right);
    }
    zipped(left, right)
}

#[inline(always)]
fn zipped(left: &mut [u64], right: &mut [u64]) -> u64 {
    let (mut a, mut b) = (3u64, 7u64);
    for (l, r) in left.iter_mut().zip(right) {
        if *r == 0 {
            return 0;
        }
        a ^= *l;
        b = b.wrapping_add(*r).wrapping_add(a);
        *l = b;
        *r = a;
    }
    1
}

#[cfg(bench)]
#[inline(never)]
fn through_call(left: &mut [u64], right: &mut [u64]) -> u64 {
    zipped(left, right)
}

// Both C entries require a nonnull, aligned, exclusive buffer of n words.
// Only the FFI conversion needs unsafe. Both implementations are safe Rust.
#[cfg(bench)]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rust_pair(data: *mut u64, n: u32, cut: u64) -> u64 {
    edit::<false>(
        unsafe { core::slice::from_raw_parts_mut(data, n as usize) },
        cut,
    )
}

#[cfg(bench)]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn called_pair(data: *mut u64, n: u32, cut: u64) -> u64 {
    edit::<true>(
        unsafe { core::slice::from_raw_parts_mut(data, n as usize) },
        cut,
    )
}

#[cfg(not(bench))]
fn display(data: &[u64]) -> String {
    format!("{data:?}").replace(' ', "")
}

#[cfg(not(bench))]
fn main() {
    let mut count = 0;
    for n in 0..=64usize {
        for index in 0..=n + 2 {
            let cut = if index == n + 2 {
                u64::MAX
            } else {
                index as u64
            };
            for mode in 0..4 {
                let mut data: Vec<_> = (1..=n)
                    .map(|i| {
                        if mode == 1 {
                            u64::MAX
                        } else {
                            ((i + count + 1) as u64).wrapping_mul(0x9e3779b97f4a7c15)
                        }
                    })
                    .collect();
                if mode >= 2 && 0 < index && index < n {
                    let at = if mode == 2 {
                        0
                    } else {
                        index.min(n - index) - 1
                    };
                    data[index + at] = 0;
                }
                let before = display(&data);
                let answer = edit::<false>(&mut data, cut);
                println!("{before} {cut} => {answer} {}", display(&data));
                count += 1;
            }
        }
    }
    assert_eq!(count, 9100);
}
