use std::hint::black_box;
use std::time::Instant;

fn pump(flags: u8) -> String {
    let mut output = String::new();
    calls::pump(flags & 1 != 0, flags & 2 != 0, flags & 4 != 0, &mut output);
    output
}

fn main() {
    if std::env::args().nth(1).is_some() {
        let start = Instant::now();
        let mut total = 0;
        for i in 0..20000 {
            total += black_box(pump(black_box(i as u8 & 7))).len();
        }
        println!("{} {}", start.elapsed().as_nanos(), total);
        return;
    }
    for i in 0..8 {
        emit("pump", &[i], &pump(i));
    }
    for (i, s) in [NATIVE_VIEW_HOOKS, calls::WORKER, calls::HEADER, calls::HOST, calls::VIEW_ONLY_ACK].iter().enumerate() {
        emit("fragment", &[i as u8], s);
    }
}

fn emit(name: &str, input: &[u8], result: &str) {
    fn hex(bytes: &[u8]) -> String {
        bytes.iter().map(|b| format!("{b:02x}")).collect()
    }
    println!("{name}\t{}\t{}", hex(input), hex(result.as_bytes()));
}
