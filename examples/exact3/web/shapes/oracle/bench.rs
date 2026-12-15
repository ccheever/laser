include!("view.rs");
mod bridge {
    include!("bridge.rs");
}
fn main() {
    use std::{hint::black_box, time::Instant};
    let k = std::env::args().nth(2).unwrap() == "k";
    let repeat: usize = std::env::args().nth(3).unwrap().parse().unwrap();
    let start = Instant::now();
    let mut hash = 1u64;
    let mut peak = 0;
    let mut total = 0;
    for _ in 0..repeat {
        let mut v = ViewFunctions::default();
        let mut names = Vec::new();
        for _ in 0..400 {
            let params = black_box("_,k,env");
            let body = black_box("return env[0]");
            let name = if k {
                let out = bridge::emit(1, &[v.bodies.len() as u32], &[params, body]);
                let (name, decl) = out.split_once('\n').unwrap();
                v.bodies.push(decl.into());
                name.into()
            } else {
                v.declare(params, body)
            };
            names.push(name);
        }
        total = 0;
        for s in names.iter().chain(&v.bodies) {
            total += s.capacity();
            peak = peak.max(s.capacity());
            for b in s.bytes() {
                hash = hash.wrapping_mul(31).wrapping_add(b as u64)
            }
        }
    }
    println!(
        "{} {hash} {} {peak} {total}",
        start.elapsed().as_nanos(),
        repeat * 400
    );
}
