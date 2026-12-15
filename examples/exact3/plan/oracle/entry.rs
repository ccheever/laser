use std::io::{BufWriter, Write};

fn main() {
    let mut cases = BufWriter::new(std::fs::File::create("entry.bin").unwrap());
    let mut count = 0;
    let mut check = |bytes: &[u8]| {
        let expected = std::str::from_utf8(bytes).is_ok_and(exact_plan::entry_identifier);
        cases
            .write_all(&(bytes.len() as u32).to_le_bytes())
            .unwrap();
        cases.write_all(bytes).unwrap();
        cases.write_all(&[expected as u8]).unwrap();
        count += 1;
    };
    for text in [
        "", "a", "App-1_2", "é", "A日", "A\0", "A/B", "A.B", "@static",
    ] {
        check(text.as_bytes());
    }
    for b in 0..=255 {
        check(&[b]);
        check(&[b'A', b]);
    }
    let mut seed = 0x1357_9bdf_u32;
    let mut next = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        seed >> 16
    };
    let alphabet = b"abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789_-";
    for i in 0..10000 {
        let len = (next() % 129) as usize;
        let mut bytes: Vec<u8> = (0..len).map(|_| alphabet[next() as usize % 64]).collect();
        if i % 2 == 0 && len > 0 {
            bytes[next() as usize % len] = next() as u8;
        }
        check(&bytes);
    }
    println!("entry: {count} vectors");
}
