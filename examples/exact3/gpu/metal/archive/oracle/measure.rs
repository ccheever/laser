fn main() {
    use std::hint::black_box;
    let k = std::env::args().nth(1).unwrap() == "K";
    let bytes: Vec<_> = (0..4 * 1024 * 1024).map(|n| (n * 19 + 93) as u8).collect();
    let start = std::time::Instant::now();
    let mut hash = [0u8; 32];
    let calls = 8;
    for _ in 0..calls {
        let loan = black_box(bytes.as_slice());
        hash = black_box(if k {
            streamed::stream_hash(&[loan])
        } else {
            sha256(loan)
        });
    }
    let ns = start.elapsed().as_nanos();
    let hex: String = hash.iter().map(|n| format!("{n:02x}")).collect();
    println!("{calls} {} {hex} {ns}", bytes.len());
}
