// @ref LLP 0049#decision-before-measurement — always enter from the same safe Rust caller.
use std::arch::aarch64::*;
use std::hint::black_box;
use std::time::Instant;

#[path = "authored/core.rs"]
mod authored;
#[path = "compact/core.rs"]
mod compact;
#[path = "ordinary/core.rs"]
mod ordinary;

type Window = fn(&[u8], &[u8], u32) -> u64;
type Carry = fn(&[u64], &[u64], &mut [u64], &mut [u64]) -> u64;
type Unfold = fn(&mut [u64]) -> u64;
type Compose = fn(&[u64], &mut [u64], &mut [u64]) -> u64;

#[cfg(tide)]
mod tide {
    unsafe extern "C" {
        #[link_name = "window"]
        fn raw_window(a: *const u8, n: u32, b: *const u8, m: u32, p: u32) -> u64;
        #[link_name = "carry"]
        fn raw_carry(
            d: *const u64,
            n: u32,
            u: *const u64,
            m: u32,
            x: *mut u64,
            a: u32,
            y: *mut u64,
            b: u32,
        ) -> u64;
        #[cfg(transfer)]
        #[link_name = "unfold"]
        fn raw_unfold(d: *mut u64, n: u32) -> u64;
    }

    pub fn window(a: &[u8], b: &[u8], p: u32) -> u64 {
        // The borrows enforce lifetime, initialized extents and exclusive edits.
        unsafe {
            raw_window(
                a.as_ptr(),
                a.len().try_into().unwrap(),
                b.as_ptr(),
                b.len().try_into().unwrap(),
                p,
            )
        }
    }

    pub fn carry(d: &[u64], u: &[u64], x: &mut [u64], y: &mut [u64]) -> u64 {
        unsafe {
            raw_carry(
                d.as_ptr(),
                d.len().try_into().unwrap(),
                u.as_ptr(),
                u.len().try_into().unwrap(),
                x.as_mut_ptr(),
                x.len().try_into().unwrap(),
                y.as_mut_ptr(),
                y.len().try_into().unwrap(),
            )
        }
    }

    #[cfg(transfer)]
    pub fn unfold(d: &mut [u64]) -> u64 {
        unsafe { raw_unfold(d.as_mut_ptr(), d.len().try_into().unwrap()) }
    }
}

fn rust_window(a: &[u8], b: &[u8], p: u32) -> u64 {
    let i = p as usize;
    match a.get(i..i + b.len()) {
        None => 2,
        Some(w) => u64::from(w == b),
    }
}

fn valid(n: usize, m: usize, a: usize, b: usize) -> bool {
    n % 4 == 0 && m == n && a == n && b == n
}

#[unsafe(no_mangle)]
fn rust_carry(d: &[u64], u: &[u64], x: &mut [u64], y: &mut [u64]) -> u64 {
    if !valid(d.len(), u.len(), x.len(), y.len()) {
        return 0;
    }
    let mut state = [0; 4];
    let input = d.rchunks_exact(4).zip(u.rchunks_exact(4));
    let out = x.rchunks_exact_mut(4).zip(y.rchunks_exact_mut(4));
    for ((kill, uses), (incoming, after)) in input.zip(out) {
        for j in 0..4 {
            after[j] = state[j] & !kill[j];
            state[j] = after[j] | uses[j];
            incoming[j] = state[j];
        }
    }
    1
}

// Give Rust the same opportunity to request vector operations as K.
#[unsafe(no_mangle)]
fn neon_carry(d: &[u64], u: &[u64], x: &mut [u64], y: &mut [u64]) -> u64 {
    if !valid(d.len(), u.len(), x.len(), y.len()) {
        return 0;
    }
    // All streams are disjoint from writes and contain a whole number of
    // rows. Each access covers exactly one half of the current four words.
    unsafe {
        let mut a = vdupq_n_u64(0);
        let mut b = a;
        let mut i = d.len();
        while i > 0 {
            i -= 4;
            let l = vbicq_u64(a, vld1q_u64(d.as_ptr().add(i)));
            let r = vbicq_u64(b, vld1q_u64(d.as_ptr().add(i + 2)));
            a = vorrq_u64(l, vld1q_u64(u.as_ptr().add(i)));
            b = vorrq_u64(r, vld1q_u64(u.as_ptr().add(i + 2)));
            vst1q_u64(y.as_mut_ptr().add(i), l);
            vst1q_u64(y.as_mut_ptr().add(i + 2), r);
            vst1q_u64(x.as_mut_ptr().add(i), a);
            vst1q_u64(x.as_mut_ptr().add(i + 2), b);
        }
    }
    1
}

fn check_window(arms: &[(&str, Window)]) {
    let mut count = 0;
    let mut check = |a: &[u8], b: &[u8], p: u32| {
        let offset = p as usize;
        let expected = if offset + b.len() > a.len() {
            2
        } else {
            u64::from(b.iter().enumerate().all(|(i, &v)| a[offset + i] == v))
        };
        for &(label, f) in arms {
            assert_eq!(f(a, b, p), expected, "{label} {a:?} {b:?} {p}");
        }
        count += 1;
    };
    let all: Vec<_> = (1u32..64)
        .map(|n| {
            (0..n.ilog2())
                .map(|i| if (n >> i) & 1 == 0 { 0u8 } else { 255 })
                .collect::<Vec<_>>()
        })
        .collect();
    for a in &all {
        for b in &all {
            for p in (0..=a.len() as u32 + 1).chain([u32::MAX]) {
                check(a, b, p);
            }
        }
    }
    let bytes: Vec<u8> = (0..=255).collect();
    for i in 0..=256 {
        check(&bytes, &bytes[i..], i as u32);
        let mut b = bytes.clone();
        if i < 256 {
            b[i] ^= 1
        }
        check(&bytes, &b, 0);
    }
    eprintln!("window {count}");
}

fn words(n: usize, seed: u64) -> Vec<u64> {
    let mut x = seed;
    (0..n)
        .map(|_| {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            x
        })
        .collect()
}

fn check_carry(arms: &[(&str, Carry)]) {
    let d = words(1026, 97453);
    let u = words(1026, 7967);
    let mut count = 0;
    let mut check = |d: &[u64], u: &[u64], a: usize, b: usize| {
        // Independent recurrence: the next completed output is the input
        // four places away. No carried variables, row loop or SIMD.
        let mut x = vec![0xaaaa_aaaa_aaaa_aaaa; a + 2];
        let mut y = vec![0x5555_5555_5555_5555; b + 2];
        let ok = d.len() == u.len() && a == b && a == u.len() && a & 3 == 0;
        if ok {
            for i in (0..a).rev() {
                let successor = if i + 4 < a { x[i + 5] } else { 0 };
                y[i + 1] = successor & !d[i];
                x[i + 1] = y[i + 1] | u[i];
            }
        }
        for &(label, f) in arms {
            let mut got_x = vec![x[0]; a + 2];
            let mut got_y = vec![y[0]; b + 2];
            let status = f(d, u, &mut got_x[1..a + 1], &mut got_y[1..b + 1]);
            assert_eq!(status, u64::from(ok), "{label}");
            assert_eq!(got_x, x, "{label} incoming and guards");
            assert_eq!(got_y, y, "{label} after and guards");
        }
        count += 1;
    };
    for n in (0..=64).chain([128, 252, 1024]) {
        check(&d[..n], &u[..n], n, n);
        check(&d[..n], &d[1..=n], n, n);
        check(&d[..n], &u[..n + 1], n, n);
        check(&d[..n + 1], &u[..n], n, n);
        check(&d[..n], &u[..n], n + 1, n);
        check(&d[..n], &u[..n], n, n + 1);
        check(&vec![0; n], &vec![u64::MAX; n], n, n);
    }
    eprintln!("carry {count}");
}

fn check_unfold(arms: &[(&str, Unfold)]) {
    let mut count = 0;
    let mut check = |d: Vec<u64>| {
        let mut expected = d.clone();
        let stop = (1..d.len()).find(|&i| d[i] == 0);
        for i in 1..stop.unwrap_or(d.len()) {
            expected[i] = d[..=i].iter().fold(0, |a, b| a ^ b);
        }
        for &(label, f) in arms {
            let mut got = vec![77; d.len() + 2];
            got[1..=d.len()].copy_from_slice(&d);
            let ok = f(&mut got[1..=d.len()]);
            assert_eq!(ok, u64::from(stop.is_none()), "{label} {d:?}");
            assert_eq!(got[1..=d.len()], expected, "{label} {d:?}");
            assert_eq!((got[0], got[d.len() + 1]), (77, 77));
        }
        count += 1;
    };
    for len in 0..=7 {
        for code in 0..3usize.pow(len) {
            check(
                (0..len)
                    .map(|i| [0, 1, u64::MAX][code / 3usize.pow(i) % 3])
                    .collect(),
            );
        }
    }
    let mut long = words(1024, 42);
    check(long.clone());
    long[1022] = 0;
    check(long);
    eprintln!(
        "unfold {count} on {:?}",
        arms.iter().map(|a| a.0).collect::<Vec<_>>()
    );
}

fn check_compose() {
    let arms: &[(&str, Compose)] = &[
        ("ordinary", |s, x, y| ordinary::compose(s, x, y).unwrap()),
        ("authored", |s, x, y| authored::compose(s, x, y).unwrap()),
        ("compact", |s, x, y| compact::compose(s, x, y).unwrap()),
    ];
    let mut statuses = [0; 3];
    let mut check = |s: &[u64], n: usize| {
        let mut x = vec![77; n];
        let mut y = vec![88; n];
        let status = if s.is_empty() || rust_carry(&s[..s.len() - 1], &s[1..], &mut x, &mut y) == 0
        {
            2
        } else {
            let stop = (1..n).find(|&i| x[i] == 0);
            for i in (1..stop.unwrap_or(n)).rev() {
                x[i] = x[..=i].iter().fold(0, |a, b| a ^ b);
            }
            u64::from(stop.is_none())
        };
        statuses[status as usize] += 1;
        for &(name, f) in arms {
            let (mut a, mut b) = (vec![77; n], vec![88; n]);
            assert_eq!(f(s, &mut a, &mut b), status, "{name}");
            assert_eq!(a, x, "{name} prefix");
            assert_eq!(b, y, "{name} after");
        }
    };
    check(&[], 0);
    for n in 0..=64 {
        let mut s = words(n + 1, 7);
        check(&s, n);
        check(&s, n + 1);
        for i in 1..=n {
            s[i] = 0;
            check(&s, n);
        }
    }
    eprintln!("compose counts (partial, complete, rejected) {statuses:?}");
}

fn time<F: Copy>(
    name: &str,
    arms: &[(&str, F)],
    seed: usize,
    reps: usize,
    mut call: impl FnMut(F) -> u64,
) {
    let n = arms.len();
    let mut elapsed = vec![0u128; n];
    for round in 0..=n {
        for j in 0..n {
            let slot = (seed + round + if seed & 1 == 0 { j } else { n - 1 - j }) % n;
            let f = black_box(arms[slot].1);
            let start = Instant::now();
            let mut success = 0;
            for _ in 0..reps {
                success += black_box(call(f));
            }
            let ns = start.elapsed().as_nanos();
            assert_eq!(success, reps as u64);
            if round > 0 {
                elapsed[slot] += ns
            }
        }
    }
    for (i, (label, _)) in arms.iter().enumerate() {
        println!("{name},{label},{},{}", reps * n, elapsed[i]);
    }
}

fn main() {
    let windows: &[(&str, Window)] = &[
        ("ordinary", |a, b, p| ordinary::window(a, b, p).unwrap()),
        ("authored", |a, b, p| authored::window(a, b, p).unwrap()),
        ("rust", rust_window),
        ("repeat", rust_window),
        #[cfg(tide)]
        ("tide", tide::window),
    ];
    let carries: &[(&str, Carry)] = &[
        ("compact", |d, u, x, y| compact::run(d, u, x, y).unwrap()),
        ("ordinary", |d, u, x, y| ordinary::run(d, u, x, y).unwrap()),
        ("authored", |d, u, x, y| authored::run(d, u, x, y).unwrap()),
        ("rust", rust_carry),
        ("repeat", rust_carry),
        ("neon", neon_carry),
        #[cfg(tide)]
        ("tide", tide::carry),
    ];
    let unfolds: &[(&str, Unfold)] = &[
        ("ordinary", |d| ordinary::unfold(d).unwrap()),
        ("authored", |d| authored::unfold(d).unwrap()),
        #[cfg(transfer)]
        ("tide", tide::unfold),
    ];
    let Some(arg) = std::env::args().nth(1) else {
        check_window(windows);
        check_carry(carries);
        check_unfold(unfolds);
        check_compose();
        return;
    };
    let seed = arg.parse().unwrap();
    let a: Vec<u8> = (0..=255).collect();
    let b = a.clone();
    let (d, u) = (words(1024, 97453), words(1024, 7967));
    let (mut x, mut y) = (vec![1; 1024], vec![2; 1024]);
    time("window", windows, seed, 32768, |f| f(&a, &b, 0));
    time("carry", carries, seed, 2048, |f| f(&d, &u, &mut x, &mut y));
    black_box((x, y));
}
