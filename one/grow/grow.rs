use std::time::Instant; use std::hint::black_box;
extern "C" { fn c_push(xs: *const u32, n: u32) -> u64; }
#[inline(never)] fn r_push(xs: &[u32]) -> u64 { let mut l: Vec<u32> = Vec::new(); for &x in xs { if x % 3 != 0 { l.push(x) } } let mut s = l.len() as u64; for x in l.iter().step_by(97) { s += *x as u64 } s }
fn main() { let mut v = 1u32; let xs: Vec<u32> = (0..1_000_000).map(|_| { v ^= v << 13; v ^= v >> 17; v ^= v << 5; v }).collect();
  for n in [10usize, 1000, 1_000_000] { let reps = 20_000_000 / n / 4; let mut a = vec![]; let mut b = vec![]; let mut c = vec![];
    for _ in 0..15 { let mut t = [0f64; 3]; for (k, r) in t.iter_mut().enumerate() { let s = Instant::now(); let mut z = 0u64; for i in 0..reps { let at = if n == 1_000_000 { 0 } else { (i * 37) % (1_000_000 - n) }; let p = black_box(&xs[at..at + n]); z = z.wrapping_add(if k == 1 { unsafe { c_push(p.as_ptr(), n as u32) } } else { r_push(p) }) } black_box(z); *r = s.elapsed().as_nanos() as f64 / (reps * n) as f64 } a.push(t[0]); b.push(t[1] / t[0]); c.push(t[2] / t[0]); }
    for x in [&mut a, &mut b, &mut c] { x.sort_by(f64::total_cmp) } println!("{n:>8} elements: Vec {:.2} ns each, list in C {:.2} [{:.2}, {:.2}] of it, Vec again {:.2} [{:.2}, {:.2}]", a[7], b[7], b[3], b[11], c[7], c[3], c[11]) } }
