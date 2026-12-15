use exact_plan::page::Page;
use std::fs::write;

fn main() {
    let mut data = Vec::new();
    let mut seed = 9876u32;
    for bits in (0..32).map(|i| 1u32 << i).chain([0, u32::MAX]).chain((0..256).map(|_| {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        seed
    })) {
        let p = Page::from_bits(bits);
        data.extend(bits.to_le_bytes());
        data.extend(p.bits().to_le_bytes());
        data.push(p.in_background() as u8);
    }
    write("page.bin", data).unwrap();
}
