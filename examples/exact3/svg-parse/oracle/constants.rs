//! Only the three original Rust constants cross at build time.
use exact_svg_parse as r;
mod k {
    include!(concat!(env!("D"), "/abi/svg.rs"));
}

fn main() {
    let m = k::svg_identity().unwrap();
    let identity = [m.a, m.b, m.c, m.d, m.e, m.f];
    let limit = k::svg_scaled_arc_limit().unwrap();
    let max = k::svg_transform_max().unwrap() as usize;
    assert!(m.ok);
    assert_eq!(identity.map(f32::to_bits), r::IDENTITY.map(f32::to_bits));
    assert_eq!(limit, r::path::SCALED_ARC_LIMIT);
    assert_eq!(max, r::TransformList::MAX);
    println!("pub const IDENTITY: [f32; 6] = {identity:?};");
    println!("pub const SCALED_ARC_LIMIT: f64 = {limit:?};");
    println!("pub const MAX: usize = {max};");
}
