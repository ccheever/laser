//! @ref LLP 0049.009.002#revision — pair the same slices and observe
//! the entire final state. All allocations belong to the caller.
use std::{hint::black_box, time::Instant};

type Batch = fn(&mut [u32], &mut [u64], u64, u32) -> u64;
type Scan = fn(&[u64], &[u64], &mut [u64], &mut [u64], u32, &mut [u64]) -> u64;

// The driver supplies paths to the generated safe bindings and the
// existing Ibex3 test, adapted to call the same slice entry as timings.
include!("bindings.rs");

struct Checked<'a>(&'a [u32]);
impl<'a> Checked<'a> {
    fn new(k: &'a [u32]) -> Option<Self> {
        k.iter().all(|&x| x < 256).then_some(Self(k))
    }
    fn add(&self, t: &mut [u64; 256], v: u64) {
        for &x in self.0 {
            t[x as usize] = t[x as usize].wrapping_add(v);
        }
    }
    fn sample(&self, t: &[u64; 256]) -> u64 {
        self.0
            .iter()
            .fold(0u64, |sum, &x| sum.wrapping_add(t[x as usize]))
    }
}

fn buckets<const RECHECK: bool>(k: &mut [u32], t: &mut [u64], v: u64, replace: u32) -> u64 {
    let Ok(t): Result<&mut [u64; 256], _> = t.try_into() else {
        return 0;
    };
    let Some(previous) = Checked::new(k) else {
        return 0;
    };
    previous.add(t, v);
    let now = if replace != u32::MAX || RECHECK {
        if replace != u32::MAX
            && let Some(first) = k.first_mut()
        {
            *first = replace;
        }
        let Some(fresh) = Checked::new(k) else {
            return 0;
        };
        fresh
    } else {
        previous
    };
    now.0.len() as u64 ^ now.sample(t)
}

// Stronger safe control. After validation every u32 key fits in u8.
// The public input remains a u32 array. No converted array is built.
fn narrow(k: &mut [u32], t: &mut [u64], v: u64, replace: u32) -> u64 {
    let Ok(t): Result<&mut [u64; 256], _> = t.try_into() else {
        return 0;
    };
    if k.iter().fold(0, |bits, &x| bits | x) >= 256 {
        return 0;
    }
    for &x in k.iter() {
        let i = x as u8 as usize;
        t[i] = t[i].wrapping_add(v);
    }
    if replace != u32::MAX
        && let Some(first) = k.first_mut()
    {
        *first = replace;
        if replace >= 256 {
            return 0;
        }
    }
    k.len() as u64
        ^ k.iter()
            .fold(0u64, |h, &x| h.wrapping_add(t[x as u8 as usize]))
}

// Independent wide arithmetic and reversed reduction order.
fn reference(k: &mut [u32], t: &mut [u64], v: u64, replace: u32) -> u64 {
    if t.len() != 256 || k.iter().max().is_some_and(|&x| x > 255) {
        return 0;
    }
    let mut counts = [0u64; 256];
    for &x in k.iter() {
        counts[x as usize] += 1;
    }
    for (dst, n) in t.iter_mut().zip(counts) {
        *dst = (*dst as u128 + (n as u128) * (v as u128)) as u64;
    }
    if !k.is_empty() && replace != u32::MAX {
        k[0] = replace;
    }
    let sum = k
        .iter()
        .rev()
        .try_fold(0u128, |h, &x| Some(h + (*t.get(x as usize)? as u128)));
    sum.map_or(0, |h| h as u64 ^ k.len() as u64)
}

fn check_batch(f: Batch) {
    let mut checked = 0;
    for n in [0usize, 1, 2, 7, 32, 255, 256, 513, 4096] {
        for m in [0, 255, 256, 257] {
            for bad in [None, Some(0), Some(n / 2), n.checked_sub(1)] {
                for replace in [u32::MAX, 0, 255, 256, 0xfffffffe] {
                    for change in [0, 11, u64::MAX] {
                        let mut k: Vec<_> =
                            (0..n + 2).map(|i| ((i * 127 + 3) % 256) as u32).collect();
                        if let Some(i) = bad
                            && i < n
                        {
                            k[i + 1] = 256;
                        }
                        let mut t: Vec<_> = (0..m + 2).map(|i| u64::MAX - i as u64).collect();
                        let (mut a, mut b) = (k.clone(), t.clone());
                        let want = reference(&mut a[1..n + 1], &mut b[1..m + 1], change, replace);
                        let got = f(&mut k[1..n + 1], &mut t[1..m + 1], change, replace);
                        assert_eq!((got, k, t), (want, a, b));
                        checked += 1;
                    }
                }
            }
        }
    }
    eprintln!("{checked} batch cases passed");
}

fn portion(d: &[u64], u: &[u64], l: &mut [u64], a: &mut [u64], st: &mut [u64]) {
    let mut v: [u64; 4] = st[..4].try_into().unwrap();
    let (d, _) = d.as_chunks::<4>();
    let (u, _) = u.as_chunks::<4>();
    let (a, _) = a.as_chunks_mut::<4>();
    let (l, _) = l.as_chunks_mut::<4>();
    assert!(a.len() == d.len() && u.len() == d.len() && l.len() == d.len());
    for i in (0..d.len()).rev() {
        for j in 0..4 {
            a[i][j] = v[j] & !d[i][j];
            v[j] = a[i][j] | u[i][j];
            l[i][j] = v[j];
        }
    }
    st[..4].copy_from_slice(&v);
}

#[inline(never)]
fn separate(d: &[u64], u: &[u64], l: &mut [u64], a: &mut [u64], st: &mut [u64]) {
    portion(d, u, l, a, st)
}

fn split<const FUSED: bool>(
    d: &[u64],
    u: &[u64],
    l: &mut [u64],
    a: &mut [u64],
    mid: u32,
    st: &mut [u64],
) -> u64 {
    let cut = mid as usize;
    let n = d.len();
    if (n | cut) & 3 != 0 || cut > n || u.len() != n || l.len() != n || a.len() != n || st.len() < 4
    {
        return 0;
    }
    st[..4].fill(0);
    if FUSED {
        portion(d, u, l, a, st);
    } else {
        separate(&d[cut..], &u[cut..], &mut l[cut..], &mut a[cut..], st);
        separate(&d[..cut], &u[..cut], &mut l[..cut], &mut a[..cut], st);
    }
    1
}

// Tuned Arm64 control. No observable work happens at the split, so
// retain its validation and fuse both ranges into one backwards loop.
fn neon(d: &[u64], u: &[u64], l: &mut [u64], a: &mut [u64], mid: u32, st: &mut [u64]) -> u64 {
    use std::arch::aarch64::*;
    let n = d.len();
    if (n | mid as usize) & 3 != 0
        || mid as usize > n
        || u.len() != n
        || l.len() != n
        || a.len() != n
        || st.len() < 4
    {
        return 0;
    }
    // SAFETY: Darwin Arm64 has NEON. Each iteration covers exactly
    // [i,i+4) of four equal slices. Rust borrows exclude write overlap.
    unsafe {
        let mut x = vdupq_n_u64(0);
        let mut y = x;
        let mut i = n;
        while i != 0 {
            i -= 4;
            let lo = vbicq_u64(x, vld1q_u64(d.as_ptr().add(i)));
            let hi = vbicq_u64(y, vld1q_u64(d.as_ptr().add(i + 2)));
            x = vorrq_u64(lo, vld1q_u64(u.as_ptr().add(i)));
            y = vorrq_u64(hi, vld1q_u64(u.as_ptr().add(i + 2)));
            vst1q_u64(a.as_mut_ptr().add(i), lo);
            vst1q_u64(a.as_mut_ptr().add(i + 2), hi);
            vst1q_u64(l.as_mut_ptr().add(i), x);
            vst1q_u64(l.as_mut_ptr().add(i + 2), y);
        }
        vst1q_u64(st.as_mut_ptr(), x);
        vst1q_u64(st.as_mut_ptr().add(2), y);
    }
    1
}

fn time_batch(f: Batch, n: usize, reps: usize) -> (f64, Vec<u64>) {
    let mut k: Vec<_> = (0..n).map(|i| ((i * 79 + i / 19) & 255) as u32).collect();
    let mut totals = vec![11; 256];
    let mut digest = 0u64;
    let start = Instant::now();
    for i in 0..reps {
        let answer = black_box(f)(&mut k, &mut totals, i as u64 + 3, black_box(u32::MAX));
        digest = digest.wrapping_add(black_box(answer));
    }
    let ns = start.elapsed().as_nanos() as f64 / reps as f64;
    totals.push(digest);
    totals.extend(k.into_iter().map(u64::from));
    (ns, totals)
}

fn time_scan(f: Scan, n: usize, reps: usize) -> (f64, Vec<u64>) {
    let d: Vec<_> = (0..n)
        .map(|i| (i as u64).wrapping_mul(0x923456789abcdef1))
        .collect();
    let u: Vec<_> = d.iter().map(|x| x.rotate_left(13)).collect();
    let (mut l, mut a, mut st) = (vec![1; n], vec![2; n], vec![3; 4]);
    let mut digest = 0u64;
    let start = Instant::now();
    for i in 0..reps {
        let cut = (i % (n / 4 + 1)) * 4;
        digest += black_box(black_box(f)(&d, &u, &mut l, &mut a, cut as u32, &mut st));
    }
    let ns = start.elapsed().as_nanos() as f64 / reps as f64;
    st.extend(l);
    st.extend(a);
    st.push(digest);
    (ns, st)
}

fn measure<T: Copy>(
    trial: usize,
    label: &str,
    arms: &[(&str, T)],
    run: fn(T, usize, usize) -> (f64, Vec<u64>),
) {
    for n in [64, 4096, 65536] {
        let mut last = None;
        for i in 0..arms.len() {
            let offset = if trial % 2 == 0 {
                i
            } else {
                arms.len() - 1 - i
            };
            let (name, f) = arms[(trial / 2 + offset) % arms.len()];
            black_box(run(f, n, 200_000 / n));
            let (ns, state) = run(f, n, 6_000_000 / n);
            if let Some(prev) = last.replace(state) {
                assert_eq!(prev, *last.as_ref().unwrap());
            }
            println!("{trial},{label},{n},{name},{ns:.3}");
        }
    }
}

fn main() {
    let Some(trial) = std::env::args().nth(1) else {
        for &(name, f) in SCANS {
            eprint!("{name} ");
            check_scan(f);
        }
        for &(name, f) in BATCHES {
            eprint!("{name} ");
            check_batch(f);
        }
        return;
    };
    let id = trial.parse().unwrap();
    measure(id, "scan", SCANS, time_scan);
    measure(id, "batch", BATCHES, time_batch);
}
