include!(env!("COLD_METHOD"));
include!(env!("BINDINGS"));

fn main() {
    let mut cases = Vec::new();
    let source = include_str!(env!("FIXTURE"));
    let pitch = source
        .split("estimated-item-height=")
        .nth(1)
        .unwrap()
        .split_whitespace()
        .next()
        .unwrap()
        .parse()
        .unwrap();
    for count in source.split("press=fill(").skip(1) {
        let n = count.split(')').next().unwrap().parse().unwrap();
        cases.extend([(pitch, 0., n), (pitch, 480., n)]);
    }
    cases.extend([
        (32., 320., 200),
        (24., 96., 64),
        (120., 0., 40),
        (3., 4., 2),
        (3., 4., 3),
        (3., 4., 4),
        (1., 2., 0),
        (1., 2., 1),
        (1., 2., 2),
        (1., 2., 3),
        (1., 2., 4),
        (1., 2., u32::MAX),
        (1e-310, 960., u32::MAX),
        (1e308, 1e-310, 6),
    ]);
    let mut seed = 12345u32;
    for _ in 0..48 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        cases.push((
            f64::from(seed % 1100 + 1) / 8.,
            f64::from(seed % 1600),
            seed % 257,
        ));
    }
    let rust = |pitch, port, n| {
        Window {
            pitch,
            port: (port != 0.).then_some(port),
        }
        .cold_count(n as usize) as u32
    };
    let laser = |pitch, port, n| ffi::web_window_cold_count(pitch, port, n).unwrap();
    if let Some(mode) = std::env::args().nth(1) {
        let start = std::time::Instant::now();
        let mut sum = 0u64;
        let call: fn(f64, f64, u32) -> u32 = if mode == "k" { laser } else { rust };
        for _ in 0..20000 {
            for &(p, h, n) in std::hint::black_box(&cases) {
                sum += u64::from(std::hint::black_box(call)(p, h, n));
            }
        }
        println!("{} {sum}", start.elapsed().as_nanos());
    } else {
        for (p, h, n) in cases {
            let expected = rust(p, h, n);
            assert_eq!(expected, laser(p, h, n));
            println!("{} {} {n} {expected}", p.to_bits(), h.to_bits());
        }
    }
}
