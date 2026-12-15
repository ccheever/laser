use std::hint::black_box;
fn main() {
    let use_k = std::env::args().nth(1).unwrap() == "k";
    let t = std::time::Instant::now();
    let mut count = 0u64;
    for i in 0..1000000 {
        let x = black_box((i % 150) as f64 - 10.);
        let (a, b) = (black_box(i % 2 == 1), black_box(i % 3 == 1));
        let (level, c, l) = if use_k {
            let mut f = [0; 2];
            (
                k::dev_battery(x, a, b, &mut f).unwrap(),
                f[0] != 0,
                f[1] != 0,
            )
        } else {
            let v = exact_pkg_device::normalize_android_battery(x, a, b);
            (v.level, v.charging, v.low_power_mode)
        };
        count = count.wrapping_add(black_box(level.to_bits() ^ c as u64 ^ ((l as u64) << 1)));
    }
    println!("{} {}", t.elapsed().as_nanos(), count);
}
