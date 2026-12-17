//! @ref LLP 0048.002#revision-before-timing — private, prevalidated
//! kernel measurements. The inputs and output are live disjoint slices.
use std::ffi::c_int;
use std::{hint::black_box, time::Instant};

unsafe extern "C" {
    fn laser_trial(top: *const u8, bottom: *const u8, dst: *mut u8, n: u32, groups: u32) -> u32;
    static trial_begin: u32;
    static trial_end: u32;
    fn ScaleRowDown2Box_NEON(top: *const u8, pitch: isize, dst: *mut u8, n: c_int);
    fn ScaleRowDown2Box_Any_NEON(top: *const u8, pitch: isize, dst: *mut u8, n: c_int);
}

#[unsafe(no_mangle)]
pub extern "C" fn laser_mismatch() -> ! {
    std::process::abort()
}

fn check_image() {
    let expected: &[u32] = include!(env!("EXPECTED"));
    let start = &raw const trial_begin;
    assert_eq!(start as usize, laser_trial as *const () as usize);
    assert_eq!(
        (&raw const trial_end as usize).checked_sub(start as usize),
        Some(4 * expected.len())
    );
    // Both symbols enclose the compiler's contiguous instruction array.
    assert_eq!(
        unsafe { std::slice::from_raw_parts(start, expected.len()) },
        expected,
        "linked words"
    );
}

include!(env!("PORTABLE"));
use controls::{chunks, intrinsics};

#[derive(Clone, Copy)]
enum Arm {
    K,
    Expert,
    Safe,
    Neon,
    Portable,
    Checked,
}
use Arm::*;

#[inline(never)]
fn shaped(a: &[u8], b: &[u8], d: &mut [u8]) -> u32 {
    let n = d.len();
    if n > i32::MAX as usize || a.len() != 2 * n || b.len() != a.len() {
        return 0;
    }
    // The harness calls only fixed schedules checked before timing.
    unsafe {
        laser_trial(
            a.as_ptr(),
            b.as_ptr(),
            d.as_mut_ptr(),
            n as u32,
            (n / include!(env!("GROUP"))) as u32,
        )
    }
}

// Check the harness inputs before timing. Shaped calls below also
// validate inside the clock. The fifth argument is unused by
// schedules without a group binding. No padding read by the K routine.
fn batch(arm: Arm, src: &[u8], dst: &mut [u8], count: usize) -> u128 {
    let n = dst.len();
    assert!(n > 0 && n <= 1920 && src.len() == 4 * n);
    let (a, b) = src.split_at(2 * n);
    let pitch = (2 * n) as isize;
    let x = a.as_ptr();
    let y = b.as_ptr();
    let d = dst.as_mut_ptr();
    let groups = (n / include!(env!("GROUP"))) as u32;
    macro_rules! time {
        ($call:expr) => {{
            let start = Instant::now();
            for _ in 0..count {
                $call;
            }
            let ns = start.elapsed().as_nanos();
            black_box(&*dst);
            ns
        }};
    }
    match arm {
        Checked => time!(shaped(a, b, dst)),
        K => time!(unsafe { laser_trial(x, y, d, n as u32, groups) }),
        Expert if n % 16 == 0 => time!(unsafe { ScaleRowDown2Box_NEON(x, pitch, d, n as c_int) }),
        Expert => time!(unsafe { ScaleRowDown2Box_Any_NEON(x, pitch, d, n as c_int) }),
        Portable => time!(ffi::downsample(a, b, dst).unwrap()),
        Safe => time!(chunks(a, b, dst)),
        Neon => time!(intrinsics(a, b, dst)),
    }
}

fn next(seed: &mut u64) -> u64 {
    *seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
    *seed
}

const WIDTHS: [usize; 5] = [16, 320, 960, 961, 1920];

fn controls(seed: &mut u64) {
    assert_eq!(shaped(&[], &[], &mut []), 1);
    assert_eq!(ffi::downsample(&[], &[], &mut []), Ok(1));
    for (n, fill) in (1..=80)
        .chain(WIDTHS)
        .map(|n| (n, None))
        .chain([0, 1, 2, 3, 255].map(|k| (32, Some(k))))
    {
        for off in [0, 1, 7, 15] {
            let mut bytes = vec![0; 4 * n + 32];
            let src = &mut bytes[off..][..4 * n];
            for x in src.iter_mut() {
                *x = (next(seed) >> 56) as u8;
            }
            if let Some(k) = fill {
                for (i, x) in src.iter_mut().enumerate() {
                    *x = if k == 255 || i % 4 < 2 { k } else { 255 - k };
                }
            }
            let mut want = vec![0xa5; n + 32];
            for i in 0..n {
                let value = [0, 1, 2 * n, 2 * n + 1]
                    .map(|j| src[2 * i + j] as usize)
                    .iter()
                    .sum::<usize>();
                want[off + i] = ((value + 2) / 4) as u8;
            }
            let mut result = vec![0xa5; n];
            assert_eq!(
                ffi::downsample(&src[..2 * n - 1], &src[2 * n..], &mut result),
                Ok(0)
            );
            assert_eq!(result, vec![0xa5; n]);
            assert_eq!(shaped(&src[..2 * n - 1], &src[2 * n..], &mut result), 0);
            assert_eq!(shaped(&src[..2 * n], &src[2 * n..], &mut result), 1);
            assert_eq!(result, want[off..][..n]);

            for arm in [K, Expert, Safe, Neon, Portable] {
                let mut got = vec![0xa5; n + 32];
                for x in &mut got[off..][..n] {
                    *x = 0xcc
                }
                batch(arm, src, &mut got[off..][..n], 1);
                assert_eq!(got, want);
            }
        }
    }
}

fn main() {
    check_image();
    let mut seed: u64 = std::env::args().nth(1).unwrap().parse().unwrap();
    controls(&mut seed);
    let mut widths = WIDTHS;
    for i in 0..4 {
        widths.swap(i, i + next(&mut seed) as usize % (5 - i));
    }
    for n in widths {
        let src: Vec<_> = (0..4 * n).map(|_| (next(&mut seed) >> 56) as u8).collect();
        let mut dst = vec![0; n];
        let reps = 3_000_000 / n;
        for arm in [K, Expert, Safe, Neon, Portable] {
            batch(arm, &src, &mut dst, reps / 4);
        }
        let phase = next(&mut seed) as usize % 2;
        for round in 0..6 {
            let mut arms = [
                ("libyuv", K, Expert),
                ("rust", K, Safe),
                ("intrinsics", K, Neon),
                ("repeat", K, K),
                ("portable", Portable, Expert),
                ("portable_rust", Portable, Safe),
                ("checked_rust", Checked, Safe),
                #[cfg(vector_trial)]
                ("checked_neon", Checked, Neon),
                #[cfg(vector_trial)]
                ("checked_libyuv", Checked, Expert),
                #[cfg(vector_trial)]
                ("bare_checked", K, Checked),
                #[cfg(vector_trial)]
                ("portable_neon", Portable, Neon),
            ];
            let len = arms.len();
            for i in 0..len - 1 {
                arms.swap(i, i + next(&mut seed) as usize % (len - i));
            }
            for (name, left, other) in arms {
                let mut take = |a| batch(a, &src, &mut dst, reps);
                let first = (round + name.len() + n + phase) % 2 == 0;
                let (a, b) = if first {
                    (take(left), take(other))
                } else {
                    let b = take(other);
                    (take(left), b)
                };
                println!("{n},{round},{name},{first},{reps},{a},{b}");
            }
        }
    }
}
