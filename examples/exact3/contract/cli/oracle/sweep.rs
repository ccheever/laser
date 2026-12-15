// Supplement the fixed vectors with exhaustive comparisons on small domains.
// Link the same optimized code and use the adapters' exact retry protocol.
use contract::{CompileError, MAX_DIAGNOSTICS};
use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;
use std::path::Path;

#[path = "abi/cap.rs"]
mod cap;
mod diff;
#[path = "abi/diff.rs"]
mod lines;
#[allow(dead_code)]
mod original;
#[path = "abi/excerpt.rs"]
mod quote;
extern crate self as cli_k;
use cap::cli_cap_diagnostics;
use lines::cli_unified;
use quote::{cli_excerpt, cli_quoted};
#[path = "diff_adapter.rs"]
mod diff_adapter;
#[allow(dead_code)]
#[path = "excerpt_adapter.rs"]
mod excerpt_adapter;

fn documents() -> Vec<String> {
    let mut docs = vec![String::new()];
    for n in 1..=7 {
        for mask in 0..1 << n {
            docs.push(
                (0..n)
                    .map(|i| if mask & (1 << i) == 0 { "x\n" } else { "y\r\n" })
                    .collect(),
            );
        }
    }
    docs
}

fn paths() -> Vec<CompileError> {
    let mut paths = Vec::new();
    for a in ["", "/", "./", "//", "a/", "../", "a/./"] {
        for b in [
            "", ".", "..", ".x", "a", "a/.", "a//b/.", "/./a", "a/../", "β",
        ] {
            for suffix in [&b""[..], &[0xff]] {
                let mut path = format!("{a}{b}").into_bytes();
                path.extend(suffix);
                paths.push(CompileError {
                    pass: "syntax",
                    id: "syntax".into(),
                    message: "x".into(),
                    span: Default::default(),
                    file: Some(Path::new(OsStr::from_bytes(&path)).into()),
                    related: Box::new([]),
                });
            }
        }
    }
    paths
}

#[path = "diff_fault.rs"]
mod diff_fault;
#[path = "excerpt_fault.rs"]
mod excerpt_fault;

fn skip(entry: &str) -> bool {
    std::env::args().nth(1).as_deref() == Some(entry)
}

fn check_adapter() {
    let path = Path::new("probe.contract");
    std::fs::write(path, "disk\n").unwrap();
    let mut error = paths().remove(0);
    error.file = Some(path.into());
    error.span.line = 1;
    error.span.col = 1;
    error.span.end_col = 2;
    let quote = original::quoted("disk", 1, 1, 2);
    let list = vec![error.clone()];
    let checks = [
        (
            "excerpt",
            excerpt_fault::excerpt(&error) == contract::excerpt(&error),
        ),
        (
            "excerpt_with",
            excerpt_fault::excerpt_with(&error, |_| Some("overlay".into()))
                == original::quoted("overlay", 1, 1, 2),
        ),
        ("quoted", excerpt_fault::quoted("disk", 1, 1, 2) == quote),
        (
            "cap_diagnostics",
            excerpt_fault::cap_diagnostics(list.clone()).len()
                == contract::cap_diagnostics(list).len(),
        ),
        (
            "unified",
            diff_fault::unified("x", "a", "b") == diff::unified("x", "a", "b"),
        ),
    ];
    std::fs::remove_file(path).unwrap();
    for (name, matched) in checks {
        if !matched && skip(name) {
            println!("mismatch {name}");
            std::process::exit(7);
        }
    }
    assert!(checks.iter().all(|(_, ok)| *ok));
}

fn main() {
    if std::env::args().len() > 1 {
        return check_adapter();
    }
    generated();
    let docs = documents();
    for a in &docs {
        for b in &docs {
            let want = diff::unified("x", a, b);
            let got = diff_adapter::unified("x", a, b);
            assert_eq!(got, want, "{a:?} -> {b:?}");
        }
    }
    let inputs = paths();
    for a in &inputs {
        for b in &inputs {
            let pair = vec![a.clone(), b.clone()];
            let want = contract::cap_diagnostics(pair.clone());
            let got = excerpt_adapter::cap_diagnostics(pair);
            assert_eq!(got.len(), want.len(), "{:?} {:?}", a.file, b.file);
            for (x, y) in got.iter().zip(want) {
                assert_eq!(
                    x.file.as_ref().unwrap().as_os_str(),
                    y.file.as_ref().unwrap().as_os_str()
                );
            }
        }
    }
    let mut count = 0;
    for c in char::MIN..=char::MAX {
        let s = format!("\t{c}");
        let want = original::quoted(&s, 9, 2, 6);
        let mut dst = [0; 40];
        let got = quote::cli_quoted(s.as_bytes(), 9, 2, 6, &mut dst[..want.len()]).unwrap();
        assert_eq!(got, want.len() as i64, "{c:?}");
        assert_eq!(&dst[..want.len()], want.as_bytes(), "{c:?}");
        count += 1;
    }
    println!(
        "sweep {} {} {count}",
        docs.len().pow(2),
        inputs.len().pow(2)
    );
}

struct Seed(u64);

impl Seed {
    fn next(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 as usize) % n
    }

    fn document(&mut self) -> String {
        let mut s = String::new();
        let alphabet = [
            "",
            "a",
            "a\n",
            "\r",
            "\n",
            "\r\n",
            "\t",
            " ",
            "\0",
            "🙂",
            "東",
            "ß",
            "\u{feff}",
            "\u{2003}",
            "\u{0301}",
            "\u{10ffff}",
        ];
        for _ in 0..self.next(18) {
            s += alphabet[self.next(alphabet.len())];
        }
        s
    }
}

fn generated() {
    let mut rng = Seed(0xa32b11e8);
    let inputs = paths();
    let mut dst = [0; 1024];
    let mut total = 0u32;
    let mut invalid = 0u32;
    for i in 0..1_000_000 {
        let mut a = rng.document();
        let b = rng.document();
        let path = rng.document();
        if i % 127 == 0 {
            a += &"\t🙂\u{feff}x".repeat(34 + rng.next(5));
        }
        assert_eq!(
            diff_adapter::unified(&path, &a, &b),
            diff::unified(&path, &a, &b),
            "{i} {path:?} {a:?} {b:?}"
        );
        let mut e = inputs[rng.next(inputs.len())].clone();
        let line = rng.next(6) as u32;
        let col = rng.next(a.len() + 3) as u32;
        let end = if i % 17 == 0 {
            u32::MAX
        } else {
            rng.next(a.len() + 3) as u32
        };
        e.span.line = line;
        e.span.col = col;
        e.span.end_col = end;
        if i % 31 == 0 {
            e.file = None;
        }
        let want = original::excerpt_with(&e, |_| Some(a.clone()));
        let got = excerpt_adapter::excerpt_with(&e, |_| Some(a.clone()));
        assert_eq!(got, want, "{i} {a:?} {line} {col} {end}");
        let want = original::quoted(&a, line, col, end);
        let got = cli_quoted(a.as_bytes(), line, col, end, &mut dst).unwrap();
        assert_eq!(got, want.len() as i64, "{i} {a:?} {line} {col} {end}");
        assert_eq!(
            &dst[..want.len()],
            want.as_bytes(),
            "{i} {a:?} {line} {col} {end}"
        );

        let mut bytes = a.into_bytes();
        let index = rng.next(bytes.len() + 1);
        bytes.insert(index, i as u8);
        let expected = match std::str::from_utf8(&bytes) {
            Ok(text) => original::excerpt_with(&e, |_| Some(text.to_owned())),
            Err(_) => {
                invalid += 1;
                assert_eq!(
                    cli_quoted(&bytes, line, col, end, &mut dst).unwrap(),
                    -2,
                    "{i} {bytes:?}"
                );
                String::new()
            }
        };
        let got = cli_excerpt(e.file.is_some(), line, col, end, 3, &bytes, &mut dst).unwrap();
        assert_eq!(
            got,
            expected.len() as i64,
            "{i} {bytes:?} {line} {col} {end}"
        );
        assert_eq!(
            &dst[..expected.len()],
            expected.as_bytes(),
            "{i} {bytes:?} {line} {col} {end}"
        );
        e.file = Some(Path::new(OsStr::from_bytes(&bytes)).into());
        let mut other = e.clone();
        let mut altered = bytes.clone();
        altered.extend_from_slice([&b"/./"[..], b"/..", b"//", b"/x/.", b""][rng.next(5)]);
        other.file = Some(Path::new(OsStr::from_bytes(&altered)).into());
        other.span.end_col = !end;
        let rows = vec![e.clone(), other, e];
        let want = contract::cap_diagnostics(rows.clone());
        let got = excerpt_adapter::cap_diagnostics(rows);
        let keys = |v: Vec<CompileError>| {
            v.into_iter()
                .map(|e| {
                    (
                        e.file.unwrap().into_path_buf().into_os_string(),
                        e.span.end_col,
                    )
                })
                .collect::<Vec<_>>()
        };
        assert_eq!(keys(got), keys(want), "{i} {bytes:?} {altered:?}");
        total += 1;
    }
    println!("seed a32b11e8 generated {total} invalid {invalid}");
}
