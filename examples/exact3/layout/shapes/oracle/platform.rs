// rustc -O oracle/platform.rs -o platform && ./platform > platform.bin
include!("hypot_inputs.rs");
use std::io::Write;
#[no_mangle]
pub extern "C" fn platform(i: usize) -> u64 {
    std::hint::black_box(slope(i))
        .hypot(std::hint::black_box(1.0))
        .to_bits()
}
fn main() {
    let inputs = std::env::args().nth(1).as_deref() == Some("inputs");
    let mut out = std::io::BufWriter::new(std::io::stdout().lock());
    for i in 0..COUNT {
        let word = if inputs {
            slope(i).to_bits()
        } else {
            platform(i)
        };
        out.write_all(&word.to_le_bytes()).unwrap();
    }
    out.flush().unwrap();
}
