use std::hint::black_box;
#[inline(never)]
fn shipping(b: u32, l: i16, m: u32, w: u32) -> u64 {
    sort::pack(
        blend(b),
        l,
        if m == 0 {
            Order::Y
        } else {
            Order::Key(w as i32)
        },
        f32::from_bits(w),
    )
}
fn main() {
    let mut seed = 2031;
    let rows: Vec<_> = (0..4096)
        .map(|i| {
            (
                i % 3,
                random(&mut seed) as i16,
                i % 2,
                random(&mut seed) & 0xfeffffff,
            )
        })
        .collect();
    let mut expected = None;
    println!("round,first,shipping_ns,k_ns,repeat_ns,checksum");
    for round in 0..24 {
        let mut times = [0; 3];
        for offset in 0..3 {
            let arm = (round + offset) % 3;
            let start = std::time::Instant::now();
            let mut digest = 0u64;
            for _ in 0..128 {
                for &(b, l, m, w) in black_box(&rows) {
                    let key = if arm == 1 {
                        k::g2_pack(b, l as u16 as u32, m, w).unwrap()
                    } else {
                        shipping(b, l, m, w)
                    };
                    digest = digest.rotate_left(7) ^ black_box(key);
                    digest = digest.wrapping_add(1);
                }
            }
            times[arm] = start.elapsed().as_nanos();
            assert_eq!(*expected.get_or_insert(digest), digest);
        }
        if round >= 3 {
            println!(
                "{round},{},{},{},{},{}",
                round % 3,
                times[0],
                times[1],
                times[2],
                expected.unwrap()
            );
        }
    }
}
