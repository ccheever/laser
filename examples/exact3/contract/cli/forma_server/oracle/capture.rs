use std::io::{BufRead, BufReader, Cursor};
use std::fmt::Write;
include!("reference.rs");

fn hex(data: &[u8]) -> String {
    let mut s = String::new();
    for b in data { write!(s, "{b:02x}").unwrap(); }
    s
}

fn main() {
    more();
    let mut inputs = vec![vec![], b"\n".to_vec(), b"ok\nnext".to_vec(),
        b"1234\r\n".to_vec(), b"a\0b".to_vec(), b"\xff\xfe\n".to_vec(),
        SMALL.as_bytes().to_vec()];
    let mut seed = 173u32;
    for n in 0..16 {
        inputs.push((0..n).map(|_| {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            (seed >> 24) as u8
        }).collect());
    }
    for input in inputs {
        for limit in [0, 4, input.len()] {
            let mut reader = BufReader::with_capacity(3, Cursor::new(&input));
            let result = read_line(&mut reader, limit).unwrap();
            let (tag, bytes) = match result {
                None => (3, vec![]), Some(None) => (2, vec![]), Some(Some(x)) => (1, x)
            };
            let consumed = reader.get_ref().position() as usize - reader.buffer().len();
            println!("line {} {limit} {tag} {consumed} {}", hex(&input), hex(&bytes));
        }
    }
}
include!("extended.rs");
