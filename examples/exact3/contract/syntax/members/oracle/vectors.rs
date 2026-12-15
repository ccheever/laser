use contract_syntax::tool::{Consequence, Tool};
use std::fmt::Write;

fn hex(s: &str) -> String {
    let mut buf = String::new();
    for b in s.bytes() {
        write!(buf, "{b:02x}").unwrap();
    }
    buf
}

fn main() {
    for (i,c) in [Consequence::Reads, Consequence::Writes, Consequence::Destroys].into_iter().enumerate() {
        println!("consequence\t{i}\t{}", hex(c.word()));
    }
    for (tool,clause) in [("show","returns"), ("α","fails"), ("edit","available"), ("",""), ("a:\0","\n")] {
        println!("tool\t{}\t{}\t{}", hex(tool),hex(clause),hex(&Tool::derive(tool,clause)));
    }
}
