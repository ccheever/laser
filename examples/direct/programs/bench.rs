//! @ref LLP 0048.004#decision-rule — identical external call sites
//! for timed batches. Check the actual linked extent and all words first.
use std::time::Instant;
include!(env!("PORTABLE"));
unsafe extern "C" {
    #[cfg(all(stereo, combined))]
    fn laser_trial(a: *const u32, d: *mut u32, n: u32, groups: u32, mode: u32, singles: u32)
    -> u32;
    #[cfg(all(stereo, not(combined)))]
    fn laser_trial(a: *const u32, d: *mut u32, n: u32, groups: u32, mode: u32) -> u32;
    #[cfg(not(stereo))]
    fn laser_trial(a: *const u32, d: *mut u32, tiles: u32) -> u32;
    static trial_begin: u32;
    static trial_end: u32;
}
#[unsafe(no_mangle)]
pub extern "C" fn laser_mismatch() -> ! {
    std::process::abort()
}

#[inline(always)]
fn leaf(a: &[u32], d: &mut [u32], _mode: u32) -> u32 {
    let n = a.len() as u32;
    // Validated by checked() or by the fixed jobs in batch().
    #[cfg(all(stereo, combined))]
    unsafe {
        laser_trial(a.as_ptr(), d.as_mut_ptr(), n, n / 8, _mode, n / 4)
    }
    #[cfg(all(stereo, not(combined)))]
    unsafe {
        laser_trial(
            a.as_ptr(),
            d.as_mut_ptr(),
            n,
            n / if cfg!(four) { 4 } else { 8 },
            _mode,
        )
    }
    #[cfg(not(stereo))]
    unsafe {
        laser_trial(a.as_ptr(), d.as_mut_ptr(), n / 16)
    }
}

#[inline(never)]
fn checked(a: &[u32], d: &mut [u32], m: u32) -> u32 {
    if a.len() != d.len() || a.len() > u32::MAX as usize {
        return 0;
    }
    #[cfg(stereo)]
    if m > 1 {
        return 0;
    }
    #[cfg(not(stereo))]
    if a.len() % 16 != 0 {
        return 0;
    }
    leaf(a, d, m)
}

#[derive(Clone, Copy)]
enum Arm {
    Checked,
    Safe,
    Neon,
    Alternate,
    Arithmetic,
    Portable,
    Leaf,
}
use Arm::*;

fn batch(arm: Arm, a: &[u32], d: &mut [u32], m: u32, reps: usize) -> u128 {
    assert!(a.len() == d.len() && a.len() <= 65536 && m < 2 && reps > 0);
    #[cfg(not(stereo))]
    assert_eq!(a.len() % 16, 0);
    macro_rules! time {
        ($e:expr) => {{
            let mut status = 1;
            let start = Instant::now();
            for _ in 0..reps {
                status &= $e;
                std::hint::black_box(&*d);
            }
            let dt = start.elapsed().as_nanos();
            assert_eq!(status, 1);
            dt
        }};
    }
    match arm {
        Checked => time!(checked(a, d, m)),
        Safe => time!(controls::safe(a, d, m)),
        Neon => time!(controls::neon(a, d, m)),
        Alternate => time!(controls::alternate(a, d, m)),
        Arithmetic => time!(controls::arithmetic(a, d, m)),
        Leaf => time!(leaf(a, d, m)),
        #[cfg(stereo)]
        Portable => time!(ffi::shape(a, d, m).unwrap()),
        #[cfg(not(stereo))]
        Portable => time!(ffi::transpose(a, d).unwrap()),
    }
}
fn rand(s: &mut u64) -> usize {
    *s = s.wrapping_mul(6364136223846793005).wrapping_add(12345);
    (*s >> 21) as usize
}
fn shuffle<T>(items: &mut [T], seed: &mut u64) {
    for i in 1..items.len() {
        items.swap(i, rand(seed) % (i + 1));
    }
}
fn start(data: &[u32], skip: usize) -> usize {
    16 - (data.as_ptr() as usize / 4) % 16 + skip
}
fn main() {
    let words: &[u32] = include!(env!("EXPECTED"));
    let ptr = &raw const trial_begin;
    assert_eq!(ptr as usize, laser_trial as *const () as usize);
    assert_eq!(
        (&raw const trial_end as usize).checked_sub(ptr as usize),
        Some(words.len() * 4)
    );
    assert_eq!(
        unsafe { std::slice::from_raw_parts(ptr, words.len()) },
        words
    );
    let mut seed = std::env::args().nth(1).unwrap().parse().unwrap();
    let mut jobs = vec![];
    for kind in 0..2 {
        #[cfg(stereo)]
        for n in [16, 128, 257, 480, 1024, 7, 15, 258, 259, 260, 261, 262, 263] {
            jobs.push((["side", "center"][kind], kind as u32, 0, n, n));
        }
        #[cfg(not(stereo))]
        for n in [1, 8, 63, 256, 4096] {
            jobs.push((["aligned", "offset"][kind], 0, kind, n, 16 * n));
        }
    }
    shuffle(&mut jobs, &mut seed);
    for (label, m, skip, n, len) in jobs {
        let input: Vec<u32> = (0..len + 48).map(|_| rand(&mut seed) as u32).collect();
        let mut out = vec![0x1abc1234; len + 48];
        let x = start(&input, skip);
        let y = start(&out, skip);
        let a = &input[x..x + len];
        let d = &mut out[y..y + len];
        let mut want = vec![0; len];
        assert_eq!(1, controls::safe(a, &mut want, m));
        for arm in [Checked, Leaf, Safe, Neon, Alternate, Arithmetic, Portable] {
            d.fill(0xdeadbeef);
            batch(arm, a, d, m, 1);
            assert_eq!(d, want);
            batch(arm, a, d, m, 1 + 24000 / len);
        }
        let reps = 1000000 / len;
        let phase = rand(&mut seed) % 2;
        for r in 0..6 {
            let mut comparisons = [
                ("safe", Checked, Safe),
                ("neon", Checked, Neon),
                ("alternate", Checked, Alternate),
                ("arithmetic", Checked, Arithmetic),
                ("bare", Leaf, Neon),
                ("boundary", Leaf, Checked),
                ("portable", Portable, Safe),
                ("repeat", Checked, Checked),
            ];
            shuffle(&mut comparisons, &mut seed);
            for (name, l, h) in comparisons {
                let first = (phase + r + name.len()) % 2 == 0;
                let mut take = |f| batch(f, a, d, m, reps);
                let (left, right) = if first {
                    (take(l), take(h))
                } else {
                    let b = take(h);
                    (take(l), b)
                };
                assert_eq!(d, want);
                println!("{label},{n},{r},{name},{first},{reps},{left},{right}");
            }
        }
        assert!(
            out[..y]
                .iter()
                .chain(&out[y + len..])
                .all(|&v| v == 0x1abc1234)
        );
    }
}
