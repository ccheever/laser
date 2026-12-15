use exact_vector::record::{Dynamic, Row};
use std::io::Write;
fn literal(bytes: &[u8]) -> String {
    let mut s = String::from("b\"");
    for c in bytes {
        s.push_str(&format!("\\x{c:02x}"))
    }
    s.push('"');
    s
}
fn emit(kind: &str, data: &[u8], answer: &[u8]) {
    let mut file = std::io::stdout().lock();
    writeln!(file, "{kind}\t{}\t{}", literal(data), literal(answer)).unwrap();
}
include!(env!("CASES"));
fn capture(b: &[u8]) -> Result<(), &'static str> {
    let result = exact_vector::record::decode_runtime(b);
    let mut answer = Vec::new();
    match result {
        Ok(ref r) => {
            answer.push(0);
            answer.extend(encode(r));
        }
        Err(msg) => answer.push(ERRORS.iter().position(|e| *e == msg).unwrap() as u8),
    }
    emit("wire", b, &answer);
    result.map(drop)
}
fn main() {
    seeded_dash_expansion_bomb_1e7_refused();
    seeded_non_finite_and_invalid_parent_refused();
    seeded_invalid_row_and_node_limit_refused();
    seeded_dash_period_overflow_and_decode_runtime_header_tree_row_guards();
    let mut seed = 12345u32;
    for i in 0..64 {
        let mut b = encode(&fixture(i));
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let j = seed as usize % b.len();
        if i % 3 == 0 {
            b.truncate(j);
        } else if i % 3 == 1 {
            b[j] ^= (seed >> 16) as u8;
        }
        let _ = capture(&b);
    }
}
include!("fixture.rs");
