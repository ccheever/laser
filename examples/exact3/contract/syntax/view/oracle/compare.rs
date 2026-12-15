use contract_syntax::{parse_cst, parse_source_partial_raw};
use std::io::{BufWriter, Write};
fn mark() {
    if std::env::var_os("CS_VIEW_EXITS").is_some() {
        eprintln!("@");
    }
    if std::env::var_os("CS_VIEW_TRACE").is_some() {
        eprintln!("{}", std::fs::metadata("calls.bin").unwrap().len());
    }
}
fn main() {
    let mut out = BufWriter::new(std::io::stdout().lock());
    for path in std::env::args().skip(1) {
        let bytes = std::fs::read(&path).unwrap();
        let mut b = &bytes[..];
        while !b.is_empty() {
            let n = u32::from_le_bytes(b[..4].try_into().unwrap()) as usize;
            let sid = u32::from_le_bytes(b[12..16].try_into().unwrap());
            let src = std::str::from_utf8(&b[16..16 + n]).unwrap();
            b = &b[16 + n..];
            mark();
            let parsed = parse_source_partial_raw(src, sid);
            if path == "cases.bin" {
                mark();
                writeln!(out, "{src:?}\t{parsed:?}\t{:?}", parse_cst(src)).unwrap();
            } else {
                writeln!(out, "{parsed:?}").unwrap();
            }
        }
    }
}
