//! Holds `ops.lsrr` against `reference.rs`, on odd numbers and random ones. `check PAIRS` for each operation. Exit 1 if anything differs.
#[repr(C)]
struct Out { bits: u64, stops: bool }
extern "C" { fn reference(op: u32, a: u64, b: u64, c: u64) -> Out; }
type Op = unsafe extern "C" fn(*const u64, usize, *const u64, usize, *const u64, usize, *mut u64, usize, *mut bool, usize);
macro_rules! ops { ($($n:ident)*) => { extern "C" { $(fn $n(a: *const u64, al: usize, b: *const u64, bl: usize, c: *const u64, cl: usize, o: *mut u64, ol: usize, s: *mut bool, sl: usize);)* }
    static OPS: &[Op] = &[$($n),*]; } }
include!("ops_list.rs");

struct Luck(u64);
impl Luck {
    fn next(&mut self) -> u64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; self.0.wrapping_mul(0x9e37_79b9_7f4a_7c15) }
    fn wide(&mut self) -> u64 {
        const ODD: [f64; 22] = [0.0, 1.0, 0.5, 1.5, 2.5, 0.1, 255.0, 256.0, 4294967295.0, 4294967296.0, 2147483647.0, 2147483648.0, 9007199254740991.0, 9007199254740992.0,
            9223372036854775808.0, 18446744073709551616.0, 1.7976931348623157e308, 2.2250738585072014e-308, 5e-324, f64::INFINITY, f64::NAN, 3.4028234663852886e38];
        let r = self.next();
        let x = match r % 8 {
            0 | 1 => ODD[(self.next() >> 8) as usize % 22].to_bits(),
            2 => ((self.next() >> 40) as f64).to_bits(),
            3 => ((self.next() >> 50) as f64 / 8.0).to_bits(),
            4 => ODD[(self.next() >> 8) as usize % 22].to_bits().wrapping_add(self.next() >> 62).wrapping_sub(1),
            5 => (self.next() as f64).to_bits(),
            _ => self.next(),
        };
        x ^ (r >> 20 & 1) << 63
    }
    fn half(&mut self) -> u64 { if self.next() >> 60 < 12 { (f64::from_bits(self.wide()) as f32).to_bits() as u64 } else { self.next() >> 32 } }
    fn word(&mut self) -> u64 { let s = self.next() >> 58; (self.next() >> s).wrapping_add(self.next() >> 62).wrapping_sub(1) }
}

fn main() {
    let pairs: usize = std::env::args().nth(1).map_or(1_000_000, |x| x.parse().unwrap());
    let next = std::sync::atomic::AtomicUsize::new(0);
    let wrong = std::sync::atomic::AtomicUsize::new(0);
    std::thread::scope(|t| for _ in 0..12 { t.spawn(|| loop {
        let k = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        if k >= OPS.len() { break }
        let mut r = Luck(k as u64 * 7919 + 88172645463325252);
        let (mut bad, mut stopped, n) = (0u64, 0u64, 4096usize);
        let (mut a, mut b, mut c) = (vec![0u64; n], vec![0u64; n], vec![0u64; n]);
        let (mut out, mut stops) = (vec![0u64; n], vec![false; n]);
        for _ in 0..pairs.div_ceil(n) {
            for i in 0..n {
                let last = [a[i], b[i]];
                for (at, v) in [&mut a[i], &mut b[i], &mut c[i]].into_iter().enumerate() {
                    *v = match KIND[k] { b'D' => r.wide(), b'S' => r.half(), _ => r.word() };
                    if at > 0 && r.next() >> 61 == 0 { *v = last[at - 1] }
                }
                if r.next() >> 61 == 0 { b[i] = a[i] }
            }
            let l = n;
            unsafe { OPS[k](a.as_ptr(), l, b.as_ptr(), l, c.as_ptr(), l, out.as_mut_ptr(), l, stops.as_mut_ptr(), l) }
            for i in 0..n {
                let want = unsafe { reference(k as u32, a[i], b[i], c[i]) };
                stopped += want.stops as u64;
                if want.stops != stops[i] || !want.stops && want.bits != out[i] {
                    if bad == 0 { println!("op{k} differs: a {:#x} b {:#x} c {:#x}: {:#x} {} but should be {:#x} {}", a[i], b[i], c[i], out[i], stops[i], want.bits, want.stops) }
                    bad += 1;
                }
            }
        }
        if bad > 0 { wrong.fetch_add(1, std::sync::atomic::Ordering::Relaxed); println!("op{k}: {bad} wrong") }
        if (22..28).contains(&k) && stopped == 0 { println!("op{k} never stopped, so this says little") }
    }); });
    let wrong = wrong.into_inner();
    println!("{} operations, {pairs} each: {wrong} differ", OPS.len());
    std::process::exit((wrong > 0) as i32)
}
