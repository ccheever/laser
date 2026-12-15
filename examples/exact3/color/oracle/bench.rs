// Same optimized caller for both implementations.
use exact_color::{mix, parse, Interpolation, Parsed, Space, Wide};
use std::hint::black_box;
use std::time::Instant;

const TEXT: [&str; 4] = [
    "color(display-p3 0.2 0.4 0.6)",
    "hsl(120 50% 50%)",
    "oklch(0.7 0.2 190 / 0.5)",
    "#fa83",
];

fn read(text: &str) -> Wide {
    match parse(black_box(text)).unwrap() {
        Parsed::Wide(w) | Parsed::Legacy(_, w) => w,
        Parsed::Current => unreachable!(),
    }
}

fn main() {
    let mut checksum = 0u64;
    let start = Instant::now();
    for i in 0..10000 {
        let a = read(TEXT[i % 4]);
        let b = read(TEXT[(i + 1) % 4]);
        let (c, alpha) = mix(&a, &b, (i % 257) as f64 / 256., Interpolation::OKLAB);
        let pixel = black_box(Wide::new(Space::SrgbLinear, c, alpha).srgb8());
        let rgb = u32::from_be_bytes([0, pixel.r, pixel.g, pixel.b]);
        checksum = checksum.rotate_left(7).wrapping_add(rgb as u64) ^ pixel.a.to_bits();
    }
    println!("{} {checksum:016x}", start.elapsed().as_nanos());
}
