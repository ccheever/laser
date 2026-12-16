use std::hint::black_box;
use std::io::{BufWriter, Write};

fn compare(src: &str, sid: u32, cst: bool) -> String {
    let stock = format!("{:?}", contract_syntax::parse_source_partial_raw(src, sid));
    let actual = format!("{:?}", adapted::parse_source_partial_raw(src, sid));
    if stock != actual {
        let n = stock
            .bytes()
            .zip(actual.bytes())
            .take_while(|(a, b)| a == b)
            .count();
        panic!("at {n} input {src:?} stock {stock} adapted {actual}")
    }
    if cst {
        let expected = format!("{:?}", contract_syntax::parse_cst(src));
        assert_eq!(
            expected,
            format!("{:?}", adapted::parse_cst(src)),
            "{src:?}"
        );
    }
    stock
}
fn bench(k: bool) {
    let input = "test \"run\" on web\n  size 1200x900\n  seed 42\n  tap \"a\" drag to \"b\" at 10 0\n  expect state list.0 == -1\n  expect layout \"x\" left == layout \"b\" right + 1 within 0.1\n";
    let _ = compare(input, 1, false);
    let start = std::time::Instant::now();
    let mut sum = 0;
    for _ in 0..10000 {
        if k {
            sum += black_box(adapted::parse_source_partial_raw(black_box(input), 1).unwrap()).tests
                [0]
            .steps
            .len();
        } else {
            sum +=
                black_box(contract_syntax::parse_source_partial_raw(black_box(input), 1).unwrap())
                    .tests[0]
                    .steps
                    .len();
        }
    }
    println!("{} {sum}", start.elapsed().as_nanos());
}
fn main() {
    let arg = std::env::args().nth(1).unwrap();
    if arg == "rust" || arg == "k" {
        return bench(arg == "k");
    }
    let mut out = BufWriter::new(std::io::stdout().lock());
    let bytes = std::fs::read(&arg).unwrap();
    let mut b = &bytes[..];
    let mut count = 0;
    while !b.is_empty() {
        let n = u32::from_le_bytes(b[..4].try_into().unwrap()) as usize;
        let sid = u32::from_le_bytes(b[12..16].try_into().unwrap());
        let src = std::str::from_utf8(&b[16..16 + n]).unwrap();
        b = &b[16 + n..];
        let stock = compare(src, sid, arg == "cases.bin");
        writeln!(out, "{stock}").unwrap();
        count += 1;
    }
    eprintln!("{count} stock/adapted comparisons");
}
