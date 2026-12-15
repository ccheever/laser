// Link only the unmodified reference. Each hex line is one little-endian case.
use exact_kernel_style::position_try::BlockTactic;

fn emit(group: &str, data: &[u8]) {
    print!("{group} ");
    for b in data {
        print!("{b:02x}");
    }
    println!();
}

fn tactic(input: [u8; 4]) {
    let mut data = input.to_vec();
    let result = BlockTactic::from_sides(input).map_or(u32::MAX, |v| u32::from_le_bytes(v.sides()));
    data.extend(result.to_le_bytes());
    emit("tactic", &data);
}

fn main() {
    tactic(BlockTactic::default().sides());
    for i in 0u32..625 {
        tactic([1, 5, 25, 125].map(|d| ((i / d) % 5) as u8));
    }
    let mut seed = 0xc0de_491du32;
    for _ in 0..64 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        tactic(seed.to_le_bytes());
    }
}
