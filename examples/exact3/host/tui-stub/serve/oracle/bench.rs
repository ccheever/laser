fn main() {
    let arg = std::env::args().nth(1).unwrap();
    if arg == "verify" {
        assert_eq!(stock::queue_trace(), adapted::queue_trace());
        return;
    }
    let trace = if arg == "k" {
        adapted::queue_trace
    } else {
        stock::queue_trace
    };
    let mut checksum = 0u64;
    let start = std::time::Instant::now();
    for _ in 0..16 {
        let observations = std::hint::black_box(trace());
        assert_eq!(observations.len(), 12_378);
        for (total, kind, payload) in observations {
            for word in [total as u64, kind as u64, payload.len() as u64] {
                checksum = checksum.rotate_left(7) ^ word;
            }
            for b in payload {
                checksum = checksum.wrapping_mul(31).wrapping_add(b as u64);
            }
        }
    }
    println!("{} {}", start.elapsed().as_nanos(), checksum);
}
