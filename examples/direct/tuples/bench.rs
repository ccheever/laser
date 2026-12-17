//! @ref LLP 0048.006#revision — benchmark only after checking the exact
//! linked bodies against the replays. All direct calls use disjoint slices.
use std::arch::aarch64::*;
use std::time::Instant;
include!(env!("PORTABLE"));
#[cfg(rgb)]
type Word = u8;
#[cfg(not(rgb))]
type Word = u32;

unsafe extern "C" {
    fn primary(a: *const Word, d: *mut Word, groups: u32, #[cfg(rgb)] pixels: u32) -> u32;
    fn secondary(a: *const Word, d: *mut Word, groups: u32, #[cfg(rgb)] pixels: u32) -> u32;
    #[cfg(not(rgb))]
    fn prior(a: *const Word, d: *mut Word, groups: u32) -> u32;
    #[cfg(rgb)]
    fn RGB24ToARGBRow_NEON(a: *const Word, d: *mut Word, n: i32);
    #[cfg(rgb)]
    fn RGB24ToARGBRow_Any_NEON(a: *const Word, d: *mut Word, n: i32);
}

#[inline(always)]
fn valid(a: &[Word], d: &[Word]) -> bool {
    if d.len() > u32::MAX as usize {
        return false;
    }
    #[cfg(rgb)]
    {
        d.len() % 4 == 0 && a.len() == d.len() - d.len() / 4
    }
    #[cfg(not(rgb))]
    {
        d.len() % 16 == 0 && a.len() == d.len()
    }
}

#[inline(always)]
fn leaf<const WHICH: usize>(a: &[Word], d: &mut [Word]) -> u32 {
    let n = d.len() as u32;
    // Caller checked lengths and exclusivity. The Any helper handles
    // arbitrary nonempty rows, the other libyuv entry needs whole eights.
    #[cfg(rgb)]
    unsafe {
        let (x, y) = (a.as_ptr(), d.as_mut_ptr());
        match WHICH {
            0 => primary(x, y, n / 64, n / 4),
            1 => secondary(x, y, n / 64, n / 4),
            _ => {
                if n % 32 != 0 {
                    RGB24ToARGBRow_Any_NEON(x, y, (n / 4) as i32)
                } else if n != 0 {
                    RGB24ToARGBRow_NEON(x, y, (n / 4) as i32)
                }
                1
            }
        }
    }
    #[cfg(not(rgb))]
    unsafe {
        let f = match WHICH {
            0 => primary,
            1 => secondary,
            _ => prior,
        };
        f(a.as_ptr(), d.as_mut_ptr(), n / 16)
    }
}

#[inline(never)]
fn checked<const WHICH: usize>(a: &[Word], d: &mut [Word]) -> u32 {
    if !valid(a, d) {
        return 0;
    }
    leaf::<WHICH>(a, d)
}

#[cfg(rgb)]
#[inline(always)]
fn plain(a: &[Word], d: &mut [Word]) {
    for (s, out) in a.chunks_exact(3).zip(d.chunks_exact_mut(4)) {
        out.copy_from_slice(&[s[0], s[1], s[2], 255]);
    }
}
#[cfg(not(rgb))]
#[inline(always)]
fn plain(a: &[Word], d: &mut [Word]) {
    for (s, out) in a.as_chunks::<16>().0.iter().zip(d.as_chunks_mut::<16>().0) {
        for i in 0..4 {
            for j in 0..4 {
                out[4 * j + i] = s[4 * i + j]
            }
        }
    }
}

#[inline(always)]
fn intrinsics<const UNROLL: usize>(a: &[Word], d: &mut [Word]) {
    let (read, write) = if cfg!(rgb) { (48, 64) } else { (16, 16) };
    let groups = d.len() / write;
    // One complete group per load and store. Separate loads let the
    // compiler schedule two independent groups when unrolling.
    #[cfg(rgb)]
    let one = |i| unsafe { vld3q_u8(a.as_ptr().add(i * read)) };
    #[cfg(rgb)]
    let mut put = |i, p: uint8x16x3_t| unsafe {
        vst4q_u8(
            d.as_mut_ptr().add(i * write),
            uint8x16x4_t(p.0, p.1, p.2, vdupq_n_u8(255)),
        );
    };
    #[cfg(not(rgb))]
    let one = |i| unsafe { vld4q_u32(a.as_ptr().add(i * read)) };
    #[cfg(not(rgb))]
    let mut put = |i, p: uint32x4x4_t| unsafe {
        let dst = d.as_mut_ptr().add(i * write);
        vst1q_u32(dst, p.0);
        vst1q_u32(dst.add(4), p.1);
        vst1q_u32(dst.add(8), p.2);
        vst1q_u32(dst.add(12), p.3);
    };
    let mut i = 0;
    if UNROLL == 2 {
        while i + 1 < groups {
            let (lo, hi) = (one(i), one(i + 1));
            put(i, lo);
            put(i + 1, hi);
            i += 2;
        }
    }
    while i < groups {
        put(i, one(i));
        i += 1
    }
    #[cfg(rgb)]
    plain(&a[groups * read..], &mut d[groups * write..]);
}

#[inline(always)]
fn rust<const N: usize>(a: &[Word], d: &mut [Word]) -> u32 {
    if !valid(a, d) {
        return 0;
    }
    if N == 0 {
        plain(a, d)
    } else {
        intrinsics::<N>(a, d)
    }
    1
}
#[unsafe(no_mangle)]
#[inline(never)]
fn neon(a: &[Word], d: &mut [Word]) -> u32 {
    rust::<1>(a, d)
}
#[unsafe(no_mangle)]
#[inline(never)]
fn double(a: &[Word], d: &mut [Word]) -> u32 {
    rust::<2>(a, d)
}

#[derive(Clone, Copy)]
enum Arm {
    K,
    Second,
    Third,
    Leaf,
    BareThird,
    Safe,
    Neon,
    Double,
    Inline,
    #[cfg(single)]
    Single,
    Portable,
}
use Arm::*;

fn batch(arm: Arm, a: &[Word], d: &mut [Word], reps: usize) -> u128 {
    assert!(valid(a, d) && reps > 0);
    macro_rules! time {
        ($e:expr) => {{
            let mut status = 1;
            let start = Instant::now();
            for _ in 0..reps {
                status &= $e;
                std::hint::black_box(&*d);
            }
            let ns = start.elapsed().as_nanos();
            assert_eq!(status, 1);
            ns
        }};
    }
    match arm {
        K => time!(checked::<0>(a, d)),
        Second => time!(checked::<1>(a, d)),
        Third => time!(checked::<2>(a, d)),
        Leaf => time!(leaf::<0>(a, d)),
        BareThird => time!(leaf::<2>(a, d)),
        Safe => time!(rust::<0>(a, d)),
        Neon => time!(neon(a, d)),
        Double => time!(double(a, d)),
        Inline => time!(rust::<2>(a, d)),
        #[cfg(single)]
        Single => time!(rust::<1>(a, d)),
        #[cfg(rgb)]
        Portable => time!(ffi::opaque(a, d).unwrap()),
        #[cfg(not(rgb))]
        Portable => time!(ffi::transpose(a, d).unwrap()),
    }
}

fn rand(s: &mut u64) -> usize {
    *s = s.wrapping_mul(6364136223846793005).wrapping_add(12345);
    (*s >> 21) as usize
}
fn shuffle<T>(items: &mut [T], seed: &mut u64) {
    for i in 1..items.len() {
        items.swap(i, rand(seed) % (i + 1))
    }
}
fn start(data: &[Word], skip: usize) -> usize {
    (64 - data.as_ptr() as usize % 64) / size_of::<Word>() + skip
}

fn main() {
    macro_rules! check {
        ($f:ident,$start:ident,$end:ident,$name:literal) => {{
            unsafe extern "C" {
                static $start: u32;
                static $end: u32;
            }
            let ptr = &raw const $start;
            let words: &[u32] = include!(concat!(env!("WORK"), "/", $name, ".rs"));
            assert_eq!(ptr as usize, $f as *const () as usize);
            assert_eq!(
                (&raw const $end as usize).checked_sub(ptr as usize),
                Some(words.len() * 4)
            );
            assert_eq!(
                unsafe { std::slice::from_raw_parts(ptr, words.len()) },
                words
            );
        }};
    }
    check!(primary, primary_begin, primary_end, "primary");
    check!(secondary, secondary_begin, secondary_end, "secondary");
    #[cfg(not(rgb))]
    check!(prior, prior_begin, prior_end, "prior");

    let mut seed = std::env::args().nth(1).unwrap().parse().unwrap();
    let mut jobs = vec![];
    for skip in 0..2 {
        for n in if cfg!(rgb) {
            [16, 320, 960, 961, 1920]
        } else {
            [1, 8, 63, 256, 4096]
        } {
            jobs.push((skip, n));
        }
        #[cfg(all(single, rgb))]
        jobs.push((skip, 975));
    }
    shuffle(&mut jobs, &mut seed);
    for (skip, n) in jobs {
        let label = ["aligned", "offset"][skip];
        let (len, size) = if cfg!(rgb) {
            (3 * n, 4 * n)
        } else {
            (16 * n, 16 * n)
        };
        let src: Vec<Word> = (0..len + 160).map(|_| rand(&mut seed) as Word).collect();
        let mut dst = vec![73; size + 160];
        let x = start(&src, skip);
        let y = start(&dst, skip);
        let a = &src[x..x + len];
        let d = &mut dst[y..y + size];
        let want: Vec<_> = (0..size)
            .map(|i| {
                if cfg!(rgb) {
                    if i % 4 == 3 { 255 } else { a[i - i / 4] }
                } else {
                    a[(i & !15) + (i % 4) * 4 + (i % 16) / 4]
                }
            })
            .collect();
        for arm in [
            K,
            Second,
            Third,
            Safe,
            Neon,
            Double,
            Inline,
            Portable,
            Leaf,
            BareThird,
            #[cfg(single)]
            Single,
        ] {
            d.fill(43);
            batch(arm, a, d, 1);
            assert_eq!(d, want);
            batch(arm, a, d, 1 + 24000 / size);
        }
        let reps = 1000000 / size;
        let phase = rand(&mut seed) % 2;
        for r in 0..6 {
            #[cfg(single)]
            let mut pairs = [
                ("single", K, Single),
                ("inline", K, Inline),
                ("neon", K, Neon),
                ("repeat", K, K),
                ("third", K, Third),
                ("second", K, Second),
            ];
            #[cfg(not(single))]
            let mut pairs = [
                ("safe", K, Safe),
                ("neon", K, Neon),
                ("double", K, Double),
                ("inline", K, Inline),
                ("second", K, Second),
                ("third", K, Third),
                ("bare", Leaf, BareThird),
                ("boundary", Leaf, K),
                ("portable", Portable, Safe),
                ("repeat", K, K),
                ("other", Second, Neon),
            ];
            shuffle(&mut pairs, &mut seed);
            for (name, l, h) in pairs {
                let first = (phase + r + name.len()) % 2 == 0;
                let mut take = |f| batch(f, a, d, reps);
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
        assert!(dst[..y].iter().chain(&dst[y + size..]).all(|&v| v == 73));
    }
}
