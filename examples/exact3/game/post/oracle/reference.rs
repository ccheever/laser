mod values;
mod more;
use exact_game_post::*;
fn bits(x: f32) -> u32 {
    if x.is_nan() { f32::NAN.to_bits() } else { x.to_bits() }
}

fn main() {
    values::values();
    more::more();
    let mut inputs = vec![0., 0.5, 1., -1., -0., -0.01, 4., f32::MAX,
                          f32::INFINITY, f32::NEG_INFINITY, f32::NAN, f32::from_bits(1)];
    let mut seed = 901u32;
    for _ in 0..64 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        inputs.push(f32::from_bits(seed));
    }
    for x in inputs {
        print!("tone {}", bits(x));
        for c in [ToneCurve::None, ToneCurve::Reinhard, ToneCurve::Filmic] {
            print!(" {}", bits(c.map(x)));
        }
        println!();
    }
}
