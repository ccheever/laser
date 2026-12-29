// A list of Laser S against `Vec`, as one would write it in Rust. Workloads and rule were fixed before the first run: 21 rounds, the two take
// turns, and it passes if the whole 95% interval of the median ratio is at most 1.05. The last column is `Vec` against itself.
use std::{hint::black_box, time::Instant};
#[repr(C)] #[derive(Clone, Copy)] pub struct Rec { a: u32, b: u32, c: u32, d: u32, e: u32, f: u32 }
type F<T> = unsafe extern "C" fn(*const T, u32) -> u64;
extern "C" { fn s_add(p: *const u32, n: u32) -> u64; fn s_pop(p: *const u32, n: u32) -> u64; fn s_read(p: *const u32, n: u32) -> u64; fn s_cut(p: *const u32, n: u32) -> u64; fn s_cut_once(p: *const u32, n: u32) -> u64;
    fn s_add_rec(p: *const Rec, n: u32) -> u64; fn s_pop_rec(p: *const Rec, n: u32) -> u64; fn s_read_rec(p: *const Rec, n: u32) -> u64; fn s_cut_rec(p: *const Rec, n: u32) -> u64; }
fn some(l: &[u32]) -> u64 { l.iter().step_by(97).fold(l.len() as u64, |s, x| s.wrapping_add(*x as u64)) }
fn some_rec(l: &[Rec]) -> u64 { l.iter().step_by(97).fold(l.len() as u64, |s, x| s.wrapping_add(x.e as u64)) }
macro_rules! rust { ($($name:ident($t:ty) $xs:ident $body:block)*) => { $(unsafe extern "C" fn $name(p: *const $t, n: u32) -> u64 { let $xs = std::slice::from_raw_parts(p, n as usize); $body })* } }
rust! {
    r_add(u32) xs { let mut l = Vec::new(); for &x in xs { if x % 3 != 0 { l.push(x) } } some(&l) }
    r_add_rec(Rec) xs { let mut l = Vec::new(); for x in xs { if x.a % 3 != 0 { l.push(*x) } } some_rec(&l) }
    r_pop(u32) xs { let mut l = xs.to_vec(); let mut s = 0u64; while let Some(x) = l.pop() { s = s.wrapping_add(x as u64) } s }
    r_pop_rec(Rec) xs { let mut l = xs.to_vec(); let mut s = 0u64; while let Some(x) = l.pop() { s = s.wrapping_add(x.a as u64) ^ x.f as u64 } s }
    r_read(u32) xs { let l = xs.to_vec(); let mut s = 0u64; for _ in 0..4 { for x in &l { s = s.wrapping_mul(3).wrapping_add(*x as u64) } } s }
    r_read_rec(Rec) xs { let l = xs.to_vec(); let mut s = 0u64; for _ in 0..4 { for x in &l { s = s.wrapping_mul(3).wrapping_add(x.c as u64) } } s }
    r_cut(u32) xs { let mut l = Vec::new(); let mut s = 0u64; for &x in xs { l.push(x); if x % 16 == 0 { s = s.wrapping_add(l.len() as u64); l.truncate(l.len() / 2) } } s.wrapping_add(some(&l)) }
    r_cut_rec(Rec) xs { let mut l = Vec::new(); let mut s = 0u64; for x in xs { l.push(*x); if x.a % 16 == 0 { s = s.wrapping_add(l.len() as u64); l.truncate(l.len() / 2) } } s.wrapping_add(some_rec(&l)) }
}
fn race<T>(name: &str, xs: &[T], s: F<T>, r: F<T>, all: &mut Vec<String>) {
    for n in [10usize, 1000, 100_000] {
        let reps = (4_000_000 / n).max(20);
        let at = |i: usize| (i * 37) % (xs.len() - n + 1);
        for i in 0..reps.min(200) { unsafe { assert_eq!(s(xs[at(i)..].as_ptr(), n as u32), r(xs[at(i)..].as_ptr(), n as u32), "{name} {n}") } }
        let mut got: [Vec<f64>; 3] = Default::default();
        for round in 0..21 {
            let mut t = [0f64; 3];
            for k in 0..3 { let k = (k + round) % 3; let f = black_box(if k == 1 { s } else { r }); let start = Instant::now(); let mut z = 0u64;
                for i in 0..reps { z ^= unsafe { f(black_box(xs[at(i)..].as_ptr()), n as u32) } } black_box(z); t[k] = start.elapsed().as_secs_f64() }
            got[0].push(t[0] * 1e9 / (reps * n) as f64); got[1].push(t[1] / t[0]); got[2].push(t[2] / t[0]);
            all.push(format!("{name},{n},{round},{},{},{}", t[0], t[1], t[2]));
        }
        for x in &mut got { x.sort_by(f64::total_cmp) }
        let [a, b, c] = &got; // ranks 6 and 16 of 21 hold the median with 97%
        println!("{name:8} {n:>6}: Vec {:6.2} ns each, Laser S {:.2} [{:.2}, {:.2}], Vec again {:.2} [{:.2}, {:.2}]  {}", a[10], b[10], b[5], b[15], c[10], c[5], c[15], if b[15] <= 1.05 { "passes" } else if b[5] > 1.05 { "MISSED" } else { "open" });
    }
}
fn main() {
    let mut v = 1u32; let mut next = || { v ^= v << 13; v ^= v >> 17; v ^= v << 5; v };
    let xs: Vec<u32> = (0..200_000).map(|_| next()).collect();
    let rs: Vec<Rec> = (0..200_000).map(|_| Rec { a: next(), b: next(), c: next(), d: next(), e: next(), f: next() }).collect();
    let mut all = vec!["what,n,round,vec,laser_s,vec_again".to_string()];
    race("add", &xs, s_add, r_add, &mut all); race("add rec", &rs, s_add_rec, r_add_rec, &mut all);
    race("pop", &xs, s_pop, r_pop, &mut all); race("pop rec", &rs, s_pop_rec, r_pop_rec, &mut all);
    race("read", &xs, s_read, r_read, &mut all); race("read rec", &rs, s_read_rec, r_read_rec, &mut all);
    race("cut", &xs, s_cut, r_cut, &mut all); race("cut once", &xs, s_cut_once, r_cut, &mut all); race("cut rec", &rs, s_cut_rec, r_cut_rec, &mut all);
    if let Some(p) = std::env::args().nth(1) { std::fs::write(p, all.join("\n") + "\n").unwrap() }
}
