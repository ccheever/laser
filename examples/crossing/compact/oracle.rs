//! @ref LLP 0049.007#trial — compute the expected prefix from an
//! immutable snapshot. The timed implementation uses only the input.

#[cfg(bench)]
#[unsafe(no_mangle)]
// The caller supplies n initialized, exclusive, aligned words.
pub unsafe extern "C" fn rust_compact(input: *mut u64, n: u32) -> u64 {
    let data = unsafe { core::slice::from_raw_parts_mut(input, n as usize) };
    let mut written = 0;
    for i in 0..data.len() {
        let x = data[i];
        if x != 0 {
            let Some(dest) = data.get_mut(written) else {
                return u64::MAX;
            };
            *dest = x;
            written += 1;
        }
    }
    written as u64
}

// Ordinary checked indexing with the same width as the K counter.
// This arm retains Rust's failure behavior, including any cold path.
#[cfg(bench)]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn narrow(input: *mut u64, n: u32) -> u64 {
    let data = unsafe { core::slice::from_raw_parts_mut(input, n as usize) };
    let mut written = 0u32;
    for i in 0..data.len() {
        let x = data[i];
        if x != 0 {
            data[written as usize] = x;
            written += 1;
        }
    }
    u64::from(written)
}

// Same public precondition. At each store written <= read < n.
// Keep this unchecked control distinct from the safe loop.
#[cfg(bench)]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tuned(data: *mut u64, n: u32) -> u64 {
    let mut written = 0;
    for read in 0..n as usize {
        let word = unsafe { data.add(read).read() };
        if word != 0 {
            unsafe { data.add(written).write(word) };
            written += 1;
        }
    }
    written as u64
}

#[cfg(not(bench))]
fn example(xs: Vec<u64>) {
    let live = xs.iter().copied().filter(|&x| x != 0).collect::<Vec<_>>();
    let mut expected = xs.clone();
    expected[..live.len()].copy_from_slice(&live);
    let show = |v: &[u64]| format!("{v:?}").replace(' ', "");
    println!("{} => {} {}", show(&xs), live.len(), show(&expected));
}

#[cfg(not(bench))]
fn main() {
    for n in 0..=10 {
        for mask in 0..1usize << n {
            example(
                (0..n)
                    .map(|i| {
                        if mask >> i & 1 == 0 {
                            0
                        } else {
                            (i as u64 + 1).wrapping_mul(0x9e3779b97f4a7c15)
                        }
                    })
                    .collect(),
            );
        }
    }
    for n in [11, 15, 16, 17, 31, 32, 33, 63, 64, 65, 127, 129, 512, 4096] {
        for mode in 0..10 {
            example(
                (0..n)
                    .map(|i| {
                        let word = (i as u64 + 1).wrapping_mul(0x9e3779b97f4a7c15);
                        match mode {
                            0 => u64::MAX,
                            1 => 0,
                            2 => word,
                            3 => {
                                if i == n - 1 {
                                    1 << 63
                                } else {
                                    0
                                }
                            }
                            4 => {
                                if i == 0 {
                                    u64::MAX
                                } else {
                                    0
                                }
                            }
                            5 => {
                                if i % 2 == 0 {
                                    0
                                } else {
                                    word
                                }
                            }
                            6 => {
                                if i < n / 2 {
                                    0
                                } else {
                                    word
                                }
                            }
                            7 => {
                                if i >= n / 2 {
                                    0
                                } else {
                                    word
                                }
                            }
                            8 => {
                                if (i / 5) % 2 == 0 {
                                    0
                                } else {
                                    1
                                }
                            }
                            _ => {
                                if word >> 61 == 0 {
                                    word
                                } else {
                                    0
                                }
                            }
                        }
                    })
                    .collect(),
            );
        }
    }
}
