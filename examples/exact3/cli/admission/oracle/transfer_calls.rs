// Compile the actual adapter conversions against the generated Rust ABI.
// Give each skipped call a valid but observably different completion.
#![allow(dead_code, unused_assignments)]
use serde_json::{Value, json};
use std::path::Path;
mod k {
    include!(env!("XCLI_BINDINGS"));
}
include!("parse.rs");
include!("loan.rs");
#[derive(Clone, Copy)]
struct Span {
    line: u32,
    col: u32,
    end_col: u32,
    source_id: u32,
}
struct Provider {
    span: Span,
    file: Option<Box<Path>>,
}
include!("calls.rs");

fn main() {
    let args: Vec<_> = std::env::args().collect();
    let fault = |name: &str| {
        if args.get(1).map(String::as_str) == Some(name) {
            args[2].parse::<u32>().unwrap()
        } else {
            0
        }
    };
    let compare = |name: &str, ok: bool| {
        if !ok {
            println!("different {name}");
            std::process::exit(1)
        }
    };
    let mut dst = vec![0; 128];
    let n = k::xcli_check_buffers(
        br#"{"buffers":[["a.contract","foo"],["b.contract","bar"]]}"#,
        &mut [0; 128],
        &mut dst,
    )
    .unwrap();
    dst.truncate(n as usize);
    compare(
        "buffer",
        buffers(dst, fault("buffer"))
            == [
                ("a.contract".into(), "foo".into()),
                ("b.contract".into(), "bar".into()),
            ],
    );
    for raw in [b"\n{} !".as_slice(), b"\n[1,]", b"{", b"[] !"] {
        let message = serde_json::from_slice::<Value>(raw)
            .unwrap_err()
            .to_string();
        for (op, tag) in [(1, 1), (2, 4)] {
            let got = syntax_error(raw, op, fault("syntax"), fault("manifest"));
            compare("syntax", got.1 == message);
            compare("manifest", got.0 == tag);
        }
    }
    let links = json!({"link":["local/a","local/b"]});
    for output in [None, Some(""), Some("release.json")] {
        compare(
            "receipt",
            publication("ios", output, &links, fault("receipt"))
                == if output.is_some() { 2 } else { 1 },
        );
    }
    for i in 0..1_000_000u32 {
        let mut expected = [1, 1, 1, 1, 1, 0, 0, 0, 0];
        let result = if i % 3 == 0 {
            expected[0] = 2;
            Ok(if i == 0 {
                String::new()
            } else {
                format!("{i}\n🐋")
            })
        } else {
            let span = Span {
                line: i,
                col: i % 23,
                end_col: i % 23 + i % 7,
                source_id: i + 1,
            };
            let file = (i % 2 == 1).then(|| Box::<Path>::from(Path::new("é.contract")));
            expected[0] = 3;
            expected[5] = u32::from(file.is_some());
            expected[6..].copy_from_slice(&[span.line, span.col, span.end_col]);
            Err(Provider { span, file })
        };
        compare("fmt", resume(result, fault("fmt")) == expected);
    }
    println!("1000000");
}
