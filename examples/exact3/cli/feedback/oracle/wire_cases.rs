#![allow(dead_code)]
mod bridge {
    pub mod library {
        include!("abi/manual.rs");
    }
}
#[path = "ad_session.rs"]
mod adapted;
pub mod identity;
#[path = "session.rs"]
mod original;
mod ops {
    pub mod feedback {
        pub use crate::identity;
    }
}
use adapted::FileRecord;
use serde_json::{json, Value};
use std::{env, fs, path::Path};

fn rust(kind: u32, s: &[u8]) -> Option<Vec<u8>> {
    macro_rules! original_line {
        ($t:ty) => {{
            let v = serde_json::from_slice::<$t>(s).ok()?;
            let mut b = serde_json::to_vec(&v).unwrap();
            b.push(b'\n');
            Some(b)
        }};
    }
    match kind {
        0 => serde_json::to_vec_pretty(&serde_json::from_slice::<original::SessionMeta>(s).ok()?)
            .ok(),
        1 => original_line!(original::CliTelemetryLine),
        2 => original_line!(original::FeedbackNote),
        3 => original_line!(original::ReceiptAck),
        _ => unreachable!(),
    }
}
fn port(kind: u32, s: &[u8]) -> Option<Vec<u8>> {
    let mut b = vec![];
    match kind {
        0 => adapted::SessionMeta::parse(s)?.emit(&mut b),
        1 => adapted::CliTelemetryLine::parse(s)?.emit(&mut b),
        2 => adapted::FeedbackNote::parse(s)?.emit(&mut b),
        3 => adapted::ReceiptAck::parse(s)?.emit(&mut b),
        _ => unreachable!(),
    }
    Some(b)
}
fn main() {
    let cases = include_str!("wire_input.jsonl")
        .lines()
        .map(|s| serde_json::from_str::<(u32, String)>(s).unwrap())
        .collect::<Vec<_>>();
    if let Some(v) = env::args().nth(1) {
        let f = if v == "k" { port } else { rust };
        let mut n = 0;
        let start = std::time::Instant::now();
        for _ in 0..2000 {
            for (k, s) in &cases[..8] {
                n += std::hint::black_box(f(*k, s.as_bytes())).unwrap().len()
            }
        }
        println!("{} {n}", start.elapsed().as_nanos());
        return;
    }
    for (k, s) in &cases {
        let a = rust(*k, s.as_bytes()).map(|v| String::from_utf8(v).unwrap());
        let b = port(*k, s.as_bytes()).map(|v| String::from_utf8(v).unwrap());
        assert_eq!(a, b, "schema={k} input={s}");
        println!("{}", json!(a))
    }
    for k in 1..=3 {
        let s = cases[k].1.as_bytes();
        for text in [
            [s, b"\r\n \n{}\r\n", s].concat(),
            [s, b"\n\xff\n", s].concat(),
            [s, b"\nnot json\n", s, b"\r\n"].concat(),
        ] {
            let path = Path::new("rows.jsonl");
            fs::write(path, text).unwrap();
            macro_rules! compare {
                ($a:ty,$b:ty) => {{
                    let a = original::read_jsonl::<$a>(path);
                    let b = adapted::read_jsonl::<$b>(path);
                    assert_eq!(
                        serde_json::to_value(a).unwrap(),
                        serde_json::to_value(b).unwrap()
                    );
                }};
            }
            match k {
                1 => compare!(original::CliTelemetryLine, adapted::CliTelemetryLine),
                2 => compare!(original::FeedbackNote, adapted::FeedbackNote),
                3 => compare!(original::ReceiptAck, adapted::ReceiptAck),
                _ => unreachable!(),
            }
        }
    }
}
