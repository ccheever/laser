use std::io::{self, Write};
fn main() {
    let mut stdout = io::BufWriter::new(io::stdout());
    let mut seed = 8271_u64;
    let special = [0, 1<<63, 1, (1<<63)+1, f64::INFINITY.to_bits(),
                   f64::NEG_INFINITY.to_bits(), f64::NAN.to_bits(), u64::MAX];
    for n in [0u32, 1, 2, 3, 7, 8, 17, 63, 129, 256] {
        let mut hits = Vec::new();
        for i in 0..n {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            let bits = if i%3 == 2 { seed } else { special[i as usize%8] };
            hits.push((f64::from_bits(bits), u32::MAX-i, i%4));
        }
        let unsorted=hits.clone();
        include!("order_expr.rs");
        stdout.write_all(&n.to_le_bytes()).unwrap();
        for (t,id,face) in unsorted.iter().chain(&hits) {
            stdout.write_all(&t.to_bits().to_le_bytes()).unwrap();
            stdout.write_all(&id.to_le_bytes()).unwrap();
            stdout.write_all(&face.to_le_bytes()).unwrap();
        }
    }
}
