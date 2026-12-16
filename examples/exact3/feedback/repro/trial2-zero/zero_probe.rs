use std::hint::black_box;
fn main() {
    let z = black_box(0.0_f64); let n = black_box(-0.0_f64);
    let q = black_box(f64::from_bits(0x7ff8000000000001)); let r = black_box(f64::from_bits(0xfff8000000000002));
    println!("max(-0,+0) {:016x}", n.max(z).to_bits());
    println!("max(+0,-0) {:016x}", z.max(n).to_bits());
    println!("min(-0,+0) {:016x}", n.min(z).to_bits());
    println!("min(+0,-0) {:016x}", z.min(n).to_bits());
    println!("0/0 {:016x}", (z / black_box(0.0)).to_bits());
    println!("inf-inf {:016x}", (black_box(f64::INFINITY) - black_box(f64::INFINITY)).to_bits());
    println!("q+1 {:016x}", (q + black_box(1.0)).to_bits());
    println!("min(q,r) {:016x}", q.min(r).to_bits());
    println!("q.to_bits {:016x}", q.to_bits());
}
