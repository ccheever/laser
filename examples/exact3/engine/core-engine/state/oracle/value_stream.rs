// Emit binary input and answer pairs from the stock evaluator in the
// same test process as the fixed vectors. Keep the stream in scratch.
use exact_plan::Value;
use std::io::Write;

pub fn generate(path: std::path::PathBuf) {
    let mut file = std::io::BufWriter::new(std::fs::File::create(path).unwrap());
    let mut seed = 0xd6e8_feb8_6659_fd93u64;
    let mut encoded = Vec::new();
    let mut expected = String::new();
    for i in 0..1_000_000 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let mut v = match i % 10 {
            0 => Value::Unit,
            1 => Value::Option(None),
            2 => Value::Bool(seed >> 63 == 1),
            3 => Value::Number(f64::from_bits(seed)),
            4 => Value::Number((seed as i64 % 1000000000000000) as f64),
            5 => Value::list(vec![]),
            6 => Value::record(vec![Value::Bool(false), Value::Unit]),
            7 => Value::str(""),
            _ => Value::str(&format!(
                "\0\r\t\n\"\\{seed}{}",
                char::from_u32((seed % 0x110000) as u32).unwrap_or('λ')
            )),
        };
        let depth = if i % 65536 == 0 {
            129
        } else {
            (seed >> 61) as usize
        };
        for j in 0..depth {
            v = match (seed.rotate_left(j as u32) & 3) as u8 {
                0 => Value::some(v),
                1 => Value::list(vec![v, Value::Option(None)]),
                2 => Value::record(vec![Value::Unit, v]),
                _ => Value::list(vec![v]),
            };
        }
        encoded.clear();
        super::values::encode(&v, &mut encoded);
        expected.clear();
        exact_core_plan::untyped(&v, &mut expected);
        for bytes in [&encoded[..], expected.as_bytes()] {
            file.write_all(&(bytes.len() as u32).to_le_bytes()).unwrap();
            file.write_all(bytes).unwrap();
        }
    }
    file.flush().unwrap();
}
