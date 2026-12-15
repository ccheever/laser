// Link the original build helper directly. It is separate from the library.
mod reference {
    include!(concat!(env!("RUST_TREE"), "/apple/images/export.rs"));
}
mod k {
    include!(env!("AIM_ABI"));
}
use k::*;
#[path = "adapter/admission.rs"]
mod admission;
#[path = "adapter/export.rs"]
mod production;

use std::{hint::black_box, time::Instant};
const SNAPSHOT: &str = include_str!(concat!(env!("RUST_TREE"), "/apple/src/snapshot.rs"));
const REVISION: &str = include_str!(concat!(env!("RUST_TREE"), "/apple/src/revision.rs"));
const OBSERVATION: &str = include_str!(concat!(env!("RUST_TREE"), "/apple/src/observation.rs"));
const ANCHOR: &str = "#[no_mangle]\npub unsafe extern \"C\" fn exact_snapshot_create";

fn k(src: &str) -> Result<String, String> {
    production::exports(src)
}

fn hex(s: &str) -> String {
    s.bytes().map(|b| format!("{b:02x}")).collect()
}

fn check(src: &str, emit: bool) {
    let expected = reference::exports(src);
    let got = k(src);
    if got != expected {
        panic!("input {src:?}, got {got:?}, expected {expected:?}");
    }
    let split = production::wide(src, 31 + src.len() % 19);
    assert_eq!(split, expected, "windowed {src:?}");
    if emit {
        let error = expected.is_err();
        let text = expected.unwrap_or_else(|e| e);
        println!("{}\t{}\t{}", hex(src), error as u8, hex(&text));
    }
}

fn sample(arm: &str) -> u128 {
    let op = if arm == "k" { k } else { reference::exports };
    let start = Instant::now();
    for _ in 0..100 {
        drop(black_box(op(black_box(SNAPSHOT)).unwrap()));
    }
    start.elapsed().as_nanos()
}

fn declarations(n: u32) -> String {
    let mut source = String::new();
    for i in 0..n {
        source.push_str(&format!(
            "#[no_mangle]\npub unsafe extern \"C\" fn exact_item_{i}() {{}}\n"
        ));
    }
    source
}

fn main() {
    let mode = std::env::args().nth(1).unwrap();
    if mode == "scale" {
        for size in [10_000, 20_000, 40_000, 80_000] {
            let source = declarations(size);
            check(&source, false);
            for i in 0..11 {
                let mut arms = ["rust", "k", "control"];
                arms.rotate_left(i % 3);
                for arm in arms {
                    let op = if arm == "k" { k } else { reference::exports };
                    let start = Instant::now();
                    drop(black_box(op(black_box(&source)).unwrap()));
                    println!("exports {size} {i} {arm} {}", start.elapsed().as_nanos());
                }
            }
        }
        return;
    }
    if mode == "bench" {
        assert_eq!(reference::exports(SNAPSHOT), k(SNAPSHOT));
        for arm in ["rust", "k"] {
            sample(arm);
        }
        for i in 0..11 {
            let mut arms = ["rust", "k", "control"];
            arms.rotate_left(i % 3);
            for arm in arms {
                println!("{i} {arm} {}", sample(arm));
            }
        }
        return;
    }
    if mode == "rust" || mode == "k" {
        println!("{}", sample(&mode));
        return;
    }
    let vectors = mode == "vectors";
    if vectors {
        for s in [
            &format!("{ANCHOR}()\n//!")[..],
            SNAPSHOT,
            REVISION,
            OBSERVATION,
            &SNAPSHOT.replace(ANCHOR, "pub unsafe extern \"C\" fn exact_snapshot_create"),
            &SNAPSHOT.repeat(2),
            &ANCHOR.replace("no_mangle", "no_manglf"),
            &ANCHOR.replace("no_mangle", "no_mangleX"),
            &ANCHOR.replace("exact_snapshot_create", "exact("),
            &ANCHOR.replace("exact_snapshot_create", "exact_("),
            &ANCHOR.replace("exact_snapshot_create", "exact_no_parens"),
            &format!("{ANCHOR}()\n{}", ANCHOR.replace("create", "creatf")),
            "",
            "pub unsafe extern \"C\" fn exact_f(",
            "#[no_mangle]\npub unsafe extern \"C\" fn bad(",
            "#[no_mangle]\npub unsafe extern \"C\" fn aaaaaa(",
            "#[no_mangle]\npub unsafe extern \"C\" fn exact_(",
            "#[no_mangle]\npub unsafe extern \"C\" fn ",
            "#[no_mangle]\npub unsafe extern \"C\" fn exact_é//!//!\r\n\r\n//!a//!\r",
            &format!("{ANCHOR}()\n{ANCHOR}()"),
            &format!("{ANCHOR}()\npub unsafe extern \"C\" fn exact_snapshot_create("),
            "pub unsafe extern \"C\" fn bad()",
            "#[no_mangle]\npub unsafe extern \"C\" fn exact_🦀(\n//!\r\n",
            &format!("//!\n//!\n{ANCHOR}()\n"),
            &format!("{ANCHOR}()\n{}", ANCHOR.replace("create", "delete")),
        ] {
            check(s, true);
        }
    }
    let choices = [
        "",
        "\n",
        "\r\n",
        "x\0",
        "\r",
        "//!//!",
        "é🌵",
        "#[no_mangle]\n",
        "pub unsafe extern \"C\" fn ",
        "exact_",
        "(",
        ANCHOR,
        "fine(",
        "junk\n",
        "//!\n",
        "pub unsafe extern \"C\" fn exact_f()",
        "\n#[no_mangle]\r\n",
        ")\n",
        "\n\n",
    ];
    let mut state = 17847_u64;
    let mut next = || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state as usize
    };
    let count = if vectors { 12 } else { 1_000_000 };
    for _ in 0..count {
        let mut s = String::new();
        for _ in 0..next() % 15 {
            s.push_str(choices[next() % choices.len()]);
        }
        check(&s, vectors);
    }
    if !vectors {
        let mut source = declarations(80_000);
        check(&source, false);
        source.push_str("#[no_mangle]\npub unsafe extern \"C\" fn exact_item_0() {}");
        check(&source, false);
        for n in 0..96 {
            let name = format!("exact_{}//!//!{}", "🦀".repeat(n), "z".repeat(n));
            let line = format!(
                "{}\r\n#[no_mangle]\r\npub unsafe extern \"C\" fn {name}()\r\n",
                "x".repeat(n)
            );
            check(&line, false);
            check(&line.repeat(2), false);
        }
        let mut buf = [0_u8; 128];
        for i in 0..count {
            let n = next() % buf.len();
            let b = &mut buf[..n];
            for c in b.iter_mut() {
                *c = if i % 3 == 0 {
                    (next() & 127) as u8
                } else {
                    next() as u8
                };
            }
            let mut diagnostic = [0; 80];
            let missing = i % 31 == 0 && n != 0;
            let data = if missing { &[][..] } else { &b[..] };
            let expected = if missing {
                "missing UTF-8 bytes; supply a string".to_string()
            } else {
                std::str::from_utf8(data)
                    .err()
                    .map_or_else(String::new, |e| e.to_string())
            };
            let size = aim_read(missing, data, &mut diagnostic).unwrap() as usize;
            assert_eq!(
                &diagnostic[..size],
                expected.as_bytes(),
                "missing={missing} {data:?}"
            );
            let ptr = if missing {
                std::ptr::null()
            } else {
                data.as_ptr()
            };
            let actual = unsafe { admission::read(ptr, n) };
            let split = unsafe { admission::read_windows(ptr, n, 4 + i % 13) };
            assert_eq!(actual, split, "missing={missing} {data:?}");
            match actual {
                Ok(text) => assert!(expected.is_empty() && text.as_bytes() == data),
                Err(error) => assert_eq!(error, expected, "missing={missing} {data:?}"),
            }
            let offset = if i % 8 == 0 {
                u32::MAX
            } else {
                u32::try_from(next() % (n + 2)).unwrap()
            };
            let len = if i % 8 == 1 {
                u32::MAX
            } else {
                u32::try_from(next() % (n + 2)).unwrap()
            };
            let expected = b
                .get(offset as usize..)
                .and_then(|s| s.get(..len as usize))
                .is_some_and(|s| std::str::from_utf8(s).is_ok());
            assert_eq!(
                aim_size_range(n as u64, offset, len).unwrap()
                    && aim_size_source(&b[offset as usize..][..len as usize], 0, len).unwrap(),
                expected,
                "window {offset} {len} {b:?}"
            );
            assert_eq!(
                aim_size_source(b, offset, len).unwrap(),
                expected,
                "{b:?} {offset} {len}"
            );
        }
        println!("{count} {count} {count}");
    }
}
