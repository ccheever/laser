use std::{
    hint::black_box,
    time::{Duration, Instant},
};
include!("spans.rs");
#[allow(dead_code)]
mod bridge {
    include!("abi/unit.rs");
}

fn main() {
    let k = std::env::args().nth(1).unwrap() == "k";
    let start = Instant::now();
    let mut checksum = 0u64;
    for i in 0..200_000 {
        let ns = black_box(i * 4093);
        let sent = Duration::new(0, ns);
        let created = Duration::new(0, ns / 2);
        let total = Duration::new(1, ns);
        let opened = black_box(start + created);
        let committed = black_box(start + total);
        let bits = if k {
            let mut words = [0; 9];
            for (j, duration) in [sent, committed - start, opened - start]
                .into_iter()
                .enumerate()
            {
                words[2 * j] = duration.as_secs();
                words[2 * j + 1] = duration.subsec_nanos() as u64;
            }
            assert_eq!(bridge::gv_readings_spans(&mut words).unwrap(), 0);
            [words[6], words[7], words[8]]
        } else {
            spans(start, opened, sent, committed).map(f64::to_bits)
        };
        for x in black_box(bits) {
            checksum = checksum.rotate_left(3) ^ x;
        }
    }
    println!("{} {checksum}", start.elapsed().as_nanos());
}
