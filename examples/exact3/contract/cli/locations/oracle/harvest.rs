use std::fmt::Write;
use std::fs;

fn hex(input: &[u8]) -> String {
    let mut s = String::new();
    for b in input {
        write!(s, "{b:02x}").unwrap();
    }
    s
}

fn main() {
    let fixture = fs::read_to_string("contract/cli/tests/it/source_map.rs").unwrap();
    let abc = fixture
        .split("contract::plan_digest(b\"")
        .nth(1)
        .unwrap()
        .split('"')
        .next()
        .unwrap();
    let mut seed = 131u32;
    let mut inputs = vec![abc.as_bytes().to_vec()];
    for n in [0, 1, 31, 32, 55, 56, 63, 64, 65, 119, 120, 128, 211] {
        inputs.push(
            (0..n)
                .map(|_| {
                    seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                    (seed >> 24) as u8
                })
                .collect(),
        );
    }
    for bytes in inputs {
        println!("digest\t{}\t{}", hex(&bytes), contract::plan_digest(&bytes));
        if let Ok(raw) = <&[u8; 32]>::try_from(bytes.as_slice()) {
            println!(
                "label\t{}\t{}",
                hex(&bytes),
                contract::contract_revision_label(raw)
            );
        }
    }
}
