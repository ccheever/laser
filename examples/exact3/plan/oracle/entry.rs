// Only the oracle and measurement driver depend on exact_plan.
use std::hint::black_box;
use std::io::{BufWriter, Write};
use std::time::Instant;

mod k {
    include!(env!("PLAN_BINDINGS"));
}

fn main() {
    let mut cases = BufWriter::new(std::fs::File::create("entry.bin").unwrap());
    let mut count = 0;
    let mut check = |bytes: &[u8]| {
        let expected = std::str::from_utf8(bytes).is_ok_and(exact_plan::entry_identifier);
        assert_eq!(k::plan_entry_identifier(bytes).unwrap(), expected, "{bytes:?}");
        cases.write_all(&(bytes.len() as u32).to_le_bytes()).unwrap();
        cases.write_all(bytes).unwrap();
        cases.write_all(&[expected as u8]).unwrap();
        count += 1;
    };
    for text in ["", "a", "App-1_2", "é", "A日", "A\0", "A/B", "A.B", "@static"] {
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
    println!("entry: {count} matched");
    let inputs = ["Snapshot_2", "x-y9", "9", "A.invalid", "longerName-100_12"];
    let measure = |laser: bool| {
        let start = Instant::now();
        let mut yes = 0u32;
        for _ in 0..40000 {
            for s in inputs {
                let s = black_box(s);
                let found = if laser {
                    k::plan_entry_identifier(s.as_bytes()).unwrap()
                } else {
                    exact_plan::entry_identifier(s)
                };
                yes += black_box(found) as u32;
            }
        }
        assert_eq!(yes, 120000);
        start.elapsed().as_nanos()
    };
    measure(false);
    measure(true);
    println!("pair,rust_ns,k_ns,control_rust_ns");
    for i in 0..15 {
        let a = measure(i % 2 == 1);
        let b = measure(i % 2 == 0);
        let (r, k) = if i % 2 == 1 { (b, a) } else { (a, b) };
        println!("{i},{r},{k},{}", measure(false));
    }
}
