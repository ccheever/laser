#![allow(dead_code)]
use exact_cli::table;
use exact_diag::{ids, Action, Applicability, Diagnostic, Fix};
use std::ffi::OsString;
use std::os::unix::ffi::{OsStrExt, OsStringExt};
mod stock {
    use super::*;
    use exact_cli::parse;
    include!("decode.rs");
}
mod bridge {
    pub mod library {
        include!(env!("XCLI_BINDINGS"));
    }
}
mod parse {
    use exact_diag::{ids, Applicability, Diagnostic, Fix, Range};
    include!("reader.rs");
}
mod args;
struct Bytes(Vec<u8>);
impl Bytes {
    fn num(&mut self, x: usize) {
        self.0.extend(u32::try_from(x).unwrap().to_le_bytes());
    }
    fn blob(&mut self, b: &[u8]) {
        self.num(b.len());
        self.0.extend(b);
    }
    fn text(&mut self, s: &str) {
        self.blob(s.as_bytes());
    }
    fn diag(&mut self, d: &Diagnostic) {
        assert_eq!(d.id, "cli.argument-encoding");
        self.num(9);
        let r = d.range.as_ref().unwrap();
        self.text(&r.file);
        for n in [r.start, r.end, r.line, r.column] {
            self.num(n)
        }
        for t in [
            d.lost.as_ref().unwrap(),
            &d.message,
            d.expected.as_ref().unwrap(),
            d.actual.as_ref().unwrap(),
        ] {
            self.text(t);
        }
        self.num(0);
        self.num(d.fixes.len());
        for f in &d.fixes {
            self.num(f.applicability as usize);
            self.text(&f.title);
            let Action::Command { argv } = &f.action else {
                panic!()
            };
            self.num(argv.len());
            for arg in argv {
                self.text(arg);
            }
        }
    }
}
fn verify(args: &[OsString], output: Option<&mut Bytes>) {
    let expected = stock::decode(args);
    let findings = expected.err().unwrap_or_default();
    let argv = std::iter::once("exact".to_owned())
        .chain(args.iter().map(|a| a.to_string_lossy().into_owned()))
        .collect::<Vec<_>>();
    let v = if findings.is_empty() {
        argv[1..]
            .iter()
            .find(|s| !s.starts_with('-'))
            .and_then(|s| table::OPERATIONS.iter().position(|o| o.verb == s))
            .map_or(0, |i| i + 1)
    } else {
        0
    };
    let json = args.iter().any(|a| a == "--json");
    let strict = args.iter().any(|a| a == "--strict");
    let got = args::arguments(args);
    assert_eq!(
        (got.json, got.strict, got.verb),
        (json, strict, v),
        "{args:?}"
    );
    assert_eq!(got.argv, argv, "{args:?}");
    assert_eq!(got.findings, findings, "{args:?}");
    if let Some(out) = output {
        let mut raw = Bytes(vec![]);
        raw.num(args.len());
        for arg in args {
            raw.blob(arg.as_bytes());
        }
        let mut expected = Bytes(vec![]);
        for n in [json as usize, strict as usize, v, argv.len()] {
            expected.num(n)
        }
        for arg in &argv {
            expected.text(arg);
        }
        expected.num(findings.len());
        for d in &findings {
            expected.diag(d);
        }
        out.blob(&raw.0);
        out.blob(&expected.0);
    }
}
fn main() {
    if let Some(task) = std::env::args().nth(1) {
        let args: Vec<OsString> = vec![
            "fix".into(),
            "--strict".into(),
            "--json".into(),
            OsString::from_vec(vec![255]),
        ];
        let start = std::time::Instant::now();
        for _ in 0..2400 {
            if task.starts_with("rust") {
                let _ = std::hint::black_box(stock::decode(&args));
            } else {
                std::hint::black_box(args::arguments(&args));
            }
        }
        println!("{} 2400", start.elapsed().as_nanos());
        return;
    }
    for (i, op) in table::OPERATIONS.iter().enumerate() {
        assert_eq!(
            bridge::library::xcli_operation(op.verb.as_bytes()).unwrap() as usize,
            i + 1
        );
    }
    assert_eq!(
        bridge::library::xcli_operation(b"not-a-real-verb").unwrap(),
        0
    );
    let mut out = Bytes(vec![]);
    for v in [
        vec![],
        vec!["help"],
        vec!["", "help"],
        vec!["-", "help"],
        vec!["--json", "--strict", "version"],
        vec!["--strict", "--json=", "verison", "help"],
        vec!["ops", "fix"],
        vec!["dev", "--", "--json"],
    ] {
        verify(
            &v.into_iter().map(OsString::from).collect::<Vec<_>>(),
            Some(&mut out),
        );
    }
    let mut seed = 777u32;
    for n in 0..100000 {
        let mut bytes = vec![];
        if n < 256 {
            bytes.push(n as u8);
        } else {
            for _ in 0..(n % 14) {
                seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                bytes.push((seed >> 24) as u8);
            }
        }
        let mut args = vec![
            OsString::from("fix"),
            OsString::from_vec(bytes),
            "--json".into(),
        ];
        if n % 2 == 0 {
            args.push(OsString::from_vec(vec![0xf0, 0x9f, 0x98]));
            args.push("--strict".into())
        }
        verify(
            &args,
            if [0, 32, 128, 193, 223, 241, 255, 301, 388, 392, 429].contains(&n) {
                Some(&mut out)
            } else {
                None
            },
        );
    }
    std::fs::write("arguments.bin", out.0).unwrap();
    println!("100008");
}
