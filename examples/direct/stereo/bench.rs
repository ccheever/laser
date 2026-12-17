//! @ref LLP 0048.003#comparison-plan — unchanged independent signed kernel.
use std::time::Instant;
include!(env!("PORTABLE"));
unsafe extern "C" {
    fn laser_trial(src: *const u32, dst: *mut u32, n: u32, blocks: u32, mode: u32) -> u32;
    static trial_begin: u32;
    static trial_end: u32;
}
#[unsafe(no_mangle)]
pub extern "C" fn laser_mismatch() -> ! {
    std::process::abort()
}

#[inline(never)]
fn checked(a: &[u32], d: &mut [u32], m: u32) -> u32 {
    if m > 1 || a.len() != d.len() || a.len() > u32::MAX as usize {
        return 0;
    }
    // Only linked to the fixed private schedules with complete 8-frame
    // groups and a scalar tail. Caller supplies exclusive output.
    unsafe {
        laser_trial(
            a.as_ptr(),
            d.as_mut_ptr(),
            a.len() as u32,
            (a.len() / 8) as u32,
            m,
        )
    }
}

#[derive(Clone, Copy)]
enum Method {
    Checked,
    Safe,
    Neon,
    Portable,
    Leaf,
}
use Method::*;

fn time(f: Method, a: &[u32], d: &mut [u32], m: u32, reps: usize) -> u128 {
    assert!(m < 2 && a.len() == d.len() && a.len() <= 1024);
    let n = a.len() as u32;
    let src = a.as_ptr();
    let out = d.as_mut_ptr();
    macro_rules! call {
        ($x:expr) => {{
            let start = Instant::now();
            let mut ok = 1;
            for _ in 0..reps {
                ok &= $x;
            }
            let t = start.elapsed().as_nanos();
            assert_eq!(ok, 1);
            std::hint::black_box(&*d);
            t
        }};
    }
    match f {
        Checked => call!(checked(a, d, m)),
        Leaf => call!(unsafe { laser_trial(src, out, n, n / 8, m) }),
        Safe => call!(controls::safe(a, d, m)),
        Neon => call!(controls::neon(a, d, m)),
        Portable => call!(ffi::shape(a, d, m).unwrap()),
    }
}

fn next(s: &mut u64) -> usize {
    *s = s.wrapping_mul(6364136223846793005).wrapping_add(1);
    (*s >> 24) as usize
}
fn main() {
    let expected: &[u32] = include!(env!("EXPECTED"));
    let begin = &raw const trial_begin;
    assert_eq!(begin as usize, laser_trial as *const () as usize);
    assert_eq!(
        (&raw const trial_end as usize).checked_sub(begin as usize),
        Some(4 * expected.len())
    );
    assert_eq!(
        unsafe { std::slice::from_raw_parts(begin, expected.len()) },
        expected
    );
    let mut seed: u64 = std::env::args().nth(1).unwrap().parse().unwrap();
    let mut jobs = vec![];
    for m in 0..2 {
        for n in [16, 128, 257, 480, 1024] {
            jobs.push((m, n));
        }
    }
    for i in 0..jobs.len() - 1 {
        jobs.swap(i, i + next(&mut seed) % (10 - i));
    }
    for (m, n) in jobs {
        let mut a: Vec<_> = (0..n).map(|_| next(&mut seed) as u32).collect();
        a[0] = 0x80007fff;
        let mut want = vec![0; n];
        controls::safe(&a, &mut want, m);
        let mut d = vec![0; n];
        for f in [Checked, Safe, Neon, Leaf, Portable] {
            d.fill(0x55555555);
            time(f, &a, &mut d, m, 1);
            assert_eq!(d, want);
            time(f, &a, &mut d, m, 250000 / n);
        }
        let reps = 2000000 / n;
        let phase = next(&mut seed) % 2;
        for r in 0..6 {
            let mut pairs = [
                ("safe", Checked, Safe),
                ("neon", Checked, Neon),
                ("portable", Portable, Safe),
                ("repeat", Checked, Checked),
                ("leaf", Leaf, Checked),
                ("bare_neon", Leaf, Neon),
            ];
            for i in 0..5 {
                pairs.swap(i, i + next(&mut seed) % (6 - i));
            }
            for (tag, l, h) in pairs {
                let first = (phase + r + tag.len()) % 2 == 0;
                let mut take = |f| time(f, &a, &mut d, m, reps);
                let (x, y) = if first {
                    (take(l), take(h))
                } else {
                    let y = take(h);
                    (take(l), y)
                };
                let mode = if m == 0 { "side" } else { "center" };
                println!("{mode},{n},{r},{tag},{first},{reps},{x},{y}");
            }
        }
    }
}
