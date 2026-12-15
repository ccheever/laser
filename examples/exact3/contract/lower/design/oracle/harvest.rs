use contract_lower::{package_band_line, package_line, package_unband};
fn main() {
    for b in [0, 1, 127, 255, 256] {
        for l in [0, 1, 9, 10, 1048575, 1048576] {
            println!("B {b} {l} {}", package_band_line(b, l));
        }
    }
    let mut seed = 1121u32;
    for n in [
        0,
        268435455,
        268435456,
        268435457,
        269484031,
        269484032,
        536870911,
        536870912,
        u32::MAX,
    ]
    .into_iter()
    .chain((0..20).map(|_| {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        seed >> 3
    })) {
        let bits = package_line(n).map_or(u64::MAX, |(b, l)| ((b as u64) << 32) | l as u64);
        println!("L {n} {bits}");
        let msg = format!("line {n} after line 000{n}.");
        println!("U {msg}\t{}", package_unband(&msg));
    }
    for msg in [
        "",
        "line ",
        "line 0",
        "line line 268435456",
        "line 9999999999999999999999",
        "pipeline 268435465line 268435466",
        "line 536870911 line 536870912",
        "line 2684354560",
        "line 268435456/",
        "line 268435456:",
        "Line 268435456",
        "line 4563402752",
    ] {
        println!("U {msg}\t{}", package_unband(msg));
    }
}
