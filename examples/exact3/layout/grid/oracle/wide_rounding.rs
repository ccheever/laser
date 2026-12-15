// Values halfway between neighboring binary32s, with or without sticky
// bits in each limb. Do the reference cast directly from Rust u128.
fn main() {
    for hi in [0x80000080_u64, 0x100000100, 0x100000101, 0x100000300] {
        for lo in [0_u64, 1, u64::MAX] {
            let x = (u128::from(hi) << 64) | u128::from(lo);
            println!("{hi} {lo} {}", (x as f32).to_bits());
        }
    }
}
