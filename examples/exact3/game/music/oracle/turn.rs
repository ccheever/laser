#[allow(dead_code)]
mod k { include!(env!("K_BINDINGS")); }

fn ordered(x: f32) -> u32 {
    if x.is_sign_negative() { !x.to_bits() } else { x.to_bits() ^ 0x80000000 }
}
fn main() {
    let mut rng = 0x6c49_15e1u32;
    let mut stats = [(0u32, 0u32);2];
    let mut samples=0;
    let fixed = [0, 0x80000000, 1, 0x7fffff, 0x800000, 0x7f800000, 0xff800000, 0x7fc01234,
                 0x7f7fffff, 0xff7fffff, 0x39800000, 0x4dc90fdb, 0x3fc90fdb, 0x40490fdb];
    for bits in fixed.into_iter().chain((0..1_000_000).map(|_| {
        rng=rng.wrapping_mul(1664525).wrapping_add(1013904223);
        rng
    })) {
        let x=f32::from_bits(bits);
        let turn=k::gm_sin_cos(x).unwrap();
        for (index,(actual,reference,platform)) in [
            (turn.sine, libm::sinf(x), x.sin()), (turn.cosine, libm::cosf(x), x.cos())
        ].into_iter().enumerate() {
            let same=|a:f32,b:f32| a.to_bits()==b.to_bits() || (a.is_nan() && b.is_nan());
            assert!(same(actual,reference),"input {bits:08x} function {index}, K {actual:?}, Rust {reference:?}");
            if !same(platform,reference) {
                let (n,worst)=&mut stats[index];
                *n+=1;
                *worst=(*worst).max(ordered(platform).abs_diff(ordered(reference)));
            }
        }
        samples+=1;
    }
    for (name,(n,worst)) in ["sinf","cosf"].into_iter().zip(stats) {
        println!("{name}, {samples} exact libm matches, {n} platform differences, max {worst} ULP");
    }
}
