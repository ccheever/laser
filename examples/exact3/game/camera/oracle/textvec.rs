// Boundary vectors for K's refusal text, formatted by Rust alone. Each line
// holds seven refusal field words and the panic text Rust prints for them.
fn main() {
    let mut bits: Vec<u32> = vec![
        0, 0x8000_0000, 1, 0x8000_0001, 0x7f80_0000, 0xff80_0000, 0x7fc0_0000, 0x7f7f_ffff,
        0xff7f_ffff, 0x0080_0000, 0x007f_ffff, 0x3f80_0000, 0xbf80_0000, 0x3f00_0000, 0x4b80_0000,
        0x4b7f_ffff, 0x4cbe_bc20, 0x3dcc_cccd, 0x4120_0000, 0x42c8_0000, 0x447a_0000,
    ];
    for b in [0x38d1_b717u32, 0x5a0e_1bca] {
        for d in 0..3 {
            bits.extend([b - d, b + d, (b - d) | 0x8000_0000]);
        }
    }
    for x in bits {
        let f = f32::from_bits(x);
        println!("10 119 {x} {x} 0 0 0\tmin > max, or either was NaN. min = {f:?}, max = {f:?}");
        println!("362 111 {x} 0 0 0 0\torbit distance must be > 0, got {f}");
        println!("374 430 {x} {x} 0 0 0\tunsupported lens: Orthographic {{ height: {f:?}, shift: Vec2 {{ x: {f:?}, y: {:?} }} }}", 0f32);
        println!("374 431 {x} 1065353216 {x} {x} 0\tunsupported lens: Perspective {{ fov_y: {f:?}, near: {:?}, shift: Vec2 {{ x: {f:?}, y: {f:?} }} }}", 1f32);
        println!("153 0 {x} 0 0 0 0\tlens shift.x={f}: use a finite shift.x offset");
    }
    for (lo, hi, len) in [(0u32, 0u32, 0u32), (9, 0, 10), (10, 0, 9), (u32::MAX, 0, 1), (0, 1, 1), (u32::MAX, u32::MAX, u32::MAX)] {
        let choice = u64::from(lo) | (u64::from(hi) << 32);
        println!("371 371 {lo} {hi} {len} 0 0\tdirector choice {choice} out of range ({len})");
    }
    for code in [0u32, 9, 11, 149, 155, 359, 378, 999] {
        println!("{code} 0 0 0 0 0 0\tinvalid camera protocol {code}");
    }
}
