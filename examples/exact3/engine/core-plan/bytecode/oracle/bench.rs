mod k {
    include!(concat!(env!("OUT_DIR"), "/abi/bytecode.rs"));
}
fn benchmark() {
    use std::{hint::black_box, time::Instant};
    let body = [
        0, 1, 2, 3, 4, 5, 6, 7, 8, 2, 3, 0, 0, 0, 35, 7, 0, 0, 0, 2, 0, 40,
    ]
    .repeat(64);
    let sample = |laser: bool| {
        let start = Instant::now();
        let mut checksum = 0u64;
        let mut dst = [0u64; 1538];
        for _ in 0..2000 {
            let code = black_box(&body);
            let mut add =
                |word| checksum = checksum.rotate_left(5).wrapping_mul(0x9e3779b185ebca87) ^ word;
            if laser {
                assert_eq!(k::cp_scan_walk(code, 0, &mut dst).unwrap(), 0);
                assert_eq!(dst[1], 256);
                dst[2..].iter().copied().for_each(add);
            } else {
                let mut s = code::Scan::default();
                s.walk(code, |i| {
                    for word in [
                        i.op as u64,
                        i.operand,
                        i.second,
                        i.third,
                        i.string.map_or(u32::MAX, |id| id.0) as u64,
                        i.function.map_or(u32::MAX, |f| f as u32) as u64,
                    ] {
                        add(word);
                    }
                });
                assert_eq!(s.instructions, 256);
            }
            checksum = black_box(checksum.wrapping_add(1));
        }
        (start.elapsed().as_nanos(), checksum)
    };
    println!("pair,rust_ns,k_ns,checksum");
    for i in 0..8 {
        let (r, k) = if i % 2 == 0 {
            (sample(false), sample(true))
        } else {
            let k = sample(true);
            (sample(false), k)
        };
        assert_eq!(r.1, k.1);
        if i > 0 {
            println!("{i},{},{},{}", r.0, k.0, r.1);
        }
    }
    println!("K scratch 12304 bytes");
}
