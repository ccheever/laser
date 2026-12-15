#[allow(dead_code)]
mod taped {
    const TAPED: bool = true;
    include!("batches.rs");
    pub fn record() {
        rig::record();
        fixes::record();
    }
}
#[allow(dead_code)]
mod untaped {
    const TAPED: bool = false;
    include!("batches.rs");
    pub fn record() {
        rig::record();
        fixes::record();
    }
}
mod around;
mod audit;
#[allow(dead_code)]
mod lens;
mod overlay;
#[allow(dead_code)]
mod rig;
use exact_game_core::*;

fn pixels(width: f32, height: f32, scale: f32) {
    let v = View::new(ViewId(0), Size { width, height }, scale);
    let [x, y] = v.size_pixels();
    for (p, n) in [(width, x), (height, y)] {
        println!("pixels {} {} {n}", p.to_bits(), scale.to_bits());
    }
}

fn main() {
    chase::ids();
    chase::follow();
    around::record();
    taped::record();
    untaped::record();
    lens::record();
    audit::record();
    let hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    audit::overflow();
    rig::record();
    overlay::record();
    overlay::proof();
    std::panic::set_hook(hook);
    include!(concat!(env!("TMPDIR"), "/sizes.rs"));
    pixels(0., 0., 0.);
    pixels(-1., f32::NAN, 1.);
    pixels(f32::INFINITY, f32::NEG_INFINITY, 1.);
    pixels(0.5, f32::from_bits(0x3efffffe), 1.);
    pixels(4294967296., 4294967040., 1.);
    let mut seed = 0x1438b2u32;
    let mut next = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        seed
    };
    for _ in 0..32 {
        pixels(f32::from_bits(next()), (next() % 1000000) as f32 / 10., 1.5);
    }
}

mod chase {
    use exact_game_core::*;
    include!(concat!(env!("TMPDIR"), "/chase.rs"));
}
