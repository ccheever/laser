// Compile the original private module at its original path.
#[path = "src/vocab/frames.rs"]
mod frames;
#[cfg(bench)]
include!("abi/v.rs");

fn main() {
    let keys = std::fs::read_to_string("keys").unwrap();
    for key in keys.lines() {
        for (i, value) in [frames::note(key), frames::command(key)].iter().enumerate() {
            let text = value.unwrap_or_default();
            println!("{i}\t{key}\t{text}\t{}", text.len());
        }
    }
    #[cfg(bench)]
    bench(&keys);
}

#[cfg(bench)]
fn bench(keys: &str) {
    use std::{hint::black_box, time::Instant};
    let mut dst = [0u8; 2048];
    for key in keys.lines() {
        for cmd in [false, true] {
            let f = if cmd {
                ffi::cli_frame_command
            } else {
                ffi::cli_frame_note
            };
            let reference = if cmd {
                frames::command(key)
            } else {
                frames::note(key)
            };
            let n = f(key.as_bytes(), &mut dst).unwrap() as usize;
            assert_eq!(&dst[..n], reference.unwrap_or_default().as_bytes());
        }
    }
    eprintln!("scratch_bytes_per_arm={}", dst.len());
    for pair in 0..6 {
        for arm in 0..2 {
            let k = (pair + arm) % 2 == 1;
            let start = Instant::now();
            let mut total = 0;
            for _ in 0..500 {
                for key in keys.lines() {
                    for cmd in [false, true] {
                        let n = if k {
                            let f = if cmd {
                                ffi::cli_frame_command
                            } else {
                                ffi::cli_frame_note
                            };
                            f(black_box(key.as_bytes()), &mut dst).unwrap() as usize
                        } else {
                            let f = if cmd { frames::command } else { frames::note };
                            let s = f(black_box(key)).unwrap_or_default().as_bytes();
                            dst[..s.len()].copy_from_slice(s);
                            s.len()
                        };
                        total += black_box(&dst[..n]).len();
                    }
                }
            }
            eprintln!(
                "pair={} k={} ns={} bytes={}",
                pair,
                k,
                start.elapsed().as_nanos(),
                total
            );
        }
    }
}
