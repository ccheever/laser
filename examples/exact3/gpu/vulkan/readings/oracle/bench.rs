use std::{hint::black_box, time::{Instant, Duration}};
include!("spans.rs");

fn main() {
    let k = std::env::args().nth(1).unwrap()=="k";
    let start = Instant::now();
    let mut checksum = 0u64;
    for i in 0..200_000 {
        let ns = black_box(i * 4093);
        let sent = Duration::new(0,ns);
        let created = Duration::new(0,ns / 2);
        let total = Duration::new(1,ns);
        let bits = if k {
            let mut words = [0, ns as u64, 1, ns as u64, 0, (ns/2) as u64, 0, 0, 0];
            assert_eq!(bridge::gv_readings_spans(&mut words).unwrap(),0);
            [words[6],words[7],words[8]]
        } else {
            spans(start, start+created, sent, start+total).map(f64::to_bits)
        };
        for x in black_box(bits) { checksum = checksum.rotate_left(3) ^ x; }
    }
    println!("{} {checksum}",start.elapsed().as_nanos());
}
