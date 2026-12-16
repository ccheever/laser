mod k {
    include!(concat!(env!("AH_ABI"), "/cases.rs"));
}

use std::time::Duration;

fn main() {
    let (mut seed, mut wide, mut recent, mut other) = (0x6745903526d27c49u64, 0, 0, 0);
    for i in 0..1_000_000 {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        let secs = match i % 3 {
            0 => {
                recent += 1;
                seed % 86400
            }
            1 => seed & 0x7fffffff,
            _ => seed,
        };
        let ns = (seed % 1_000_000_000) as u32;
        let duration = Duration::new(secs, ns);
        if secs > i64::MAX as u64 {
            wide += 1;
        }
        let mut output = [0; 2];
        assert!(k::ah_clock_sample(secs, ns, &mut output).unwrap());
        assert_eq!(
            output,
            [
                (duration.as_secs_f64() * 1000.).to_bits(),
                duration.as_nanos() as u64
            ]
        );
        let code = (seed % 22) as u32;
        let answer = match code {
            2 => 0,
            0 => 1,
            4 => 2,
            5 | 6 | 8 => 3,
            1 => 4,
            _ => {
                other += 1;
                5
            }
        };
        assert_eq!(k::ah_clock_verdict(code).unwrap(), answer);
    }
    println!("1000000 {wide} {recent} {other}");
}
