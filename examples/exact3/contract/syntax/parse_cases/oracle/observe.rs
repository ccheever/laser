// Compile this observer twice to keep Cargo's crate identities disjoint.
use contract_syntax::{fmt, fmt_slate, migrate, parse_source_partial, parse_source_partial_raw};
use std::io::{BufWriter, Write};

#[cfg(reference)]
#[allow(dead_code)]
mod lexer {
    include!(env!("LEX_OBSERVER"));
    pub fn observe() {
        let bytes = std::fs::read("inputs.bin").unwrap();
        let mut input = bytes.as_slice();
        let mut out = BufWriter::new(std::fs::File::create("cases.bin").unwrap());
        let mut counts = [0; 4];
        while !input.is_empty() {
            let [n, line, col, id] = std::array::from_fn(|_| super::next(&mut input));
            let s = std::str::from_utf8(input.split_off(..n as usize).unwrap()).unwrap();
            let (a,b,c) = record(s, Span::at(line,col,col,id), &mut out);
            for (total, delta) in counts.iter_mut().zip([1,a,b,c]) {
                *total += delta;
            }
        }
        out.flush().unwrap();
        println!("lex {counts:?}");
    }
}

fn next(bytes: &mut &[u8]) -> u32 {
    u32::from_le_bytes(bytes.split_off(..4).unwrap().try_into().unwrap())
}

fn observe() {
    let data = std::fs::read("queries.bin").unwrap();
    let mut bytes = data.as_slice();
    let mut out = BufWriter::new(std::fs::File::create(std::env::args().nth(1).unwrap()).unwrap());
    let mut counts = [0; 5];
    let mut refused = 0;
    let mut partial = 0;
    while !bytes.is_empty() {
        let op = next(&mut bytes);
        let n = next(&mut bytes) as usize;
        let id = next(&mut bytes);
        let src = std::str::from_utf8(bytes.split_off(..n).unwrap()).unwrap();
        counts[op as usize-1] += 1;
        let answer = match op {
            1 | 2 => {
                let result = if op==1 {parse_source_partial(src,id)} else {parse_source_partial_raw(src,id)};
                if let Err(p) = &result {
                    refused += 1;
                    partial += usize::from(p.file.is_some());
                }
                // Each call has one source. Its expression map has at most
                // one hash key. Debug retains ordered diagnostics and spans.
                format!("{result:?}")
            }
            3 => format!("{:?}",fmt::format(src)),
            4 => format!("{:?}",fmt_slate::format_slate(src)),
            5 => format!("{:?}",migrate::migrate(src)),
            _ => unreachable!(),
        };
        out.write_all(&u32::try_from(answer.len()).unwrap().to_le_bytes()).unwrap();
        out.write_all(answer.as_bytes()).unwrap();
    }
    out.flush().unwrap();
    println!("requests {counts:?} errors {refused} partial {partial}");
}

fn main() {
    #[cfg(reference)]
    lexer::observe();
    std::thread::Builder::new().stack_size(64 << 20).spawn(observe).unwrap().join().unwrap();
}
