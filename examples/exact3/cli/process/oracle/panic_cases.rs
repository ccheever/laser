#![allow(dead_code)]
mod bridge {
    pub mod library {
        include!(env!("XCLI_BINDINGS"));
    }
}
mod panic;
mod parse;
use exact_diag::{Action, Diagnostic};
use std::io::Write;
fn append(b: &mut Vec<u8>, s: &str) {
    b.extend((s.len() as u32).to_le_bytes());
    b.extend(s.as_bytes());
}
fn record(d: &Diagnostic) -> Vec<u8> {
    let mut b = Vec::new();
    b.extend(
        match d.id.as_str() {
            "cli.internal" => 1u32,
            "cli.output-failed" => 2,
            _ => panic!(),
        }
        .to_le_bytes(),
    );
    append(&mut b, &d.message);
    append(&mut b, d.lost.as_deref().unwrap());
    for field in [&d.expected, &d.actual] {
        b.extend(u32::from(field.is_some()).to_le_bytes());
        if let Some(v) = field {
            append(&mut b, v);
        }
    }
    let f = &d.fixes[0];
    append(&mut b, &f.title);
    let Action::Command { argv } = &f.action else {
        panic!()
    };
    b.extend((argv.len() as u32).to_le_bytes());
    for s in argv {
        append(&mut b, s);
    }
    b
}
fn main() {
    if let Some(kind) = std::env::args().nth(1) {
        if kind.ends_with("-records") {
            let adapted = kind.starts_with("adapter");
            let start = std::time::Instant::now();
            for _ in 0..2400 {
                let file = std::hint::black_box("/registry/a/src/module/../lib.rs");
                let location = if adapted {
                    panic::public_location(file)
                } else {
                    exact_cli::public_location(file)
                };
                let record = if adapted {
                    panic::internal("boom 7", Some(&location))
                } else {
                    exact_cli::internal("boom 7", Some(&location))
                };
                std::hint::black_box(record);
                let output = if adapted {
                    panic::output_failed("stdout", "full")
                } else {
                    exact_cli::output_failed("stdout", "full")
                };
                std::hint::black_box(output);
            }
            println!("{} 2400", start.elapsed().as_nanos());
            return;
        }
        std::panic::set_hook(Box::new(|info| {
            let ok = exact_cli::panic_record(info) == panic::panic_record(info);
            std::process::exit(if ok { 0 } else { 1 });
        }));
        if kind == "opaque" {
            std::panic::panic_any(5738usize)
        }
        if kind == "owned" {
            std::panic::panic_any("owned".to_string())
        }
        panic!("boom {}", 7);
    }
    let mut cases = vec![];
    for file in [
        "cli/src/parse.rs",
        "/opt/cargo/registry/src/index.crates.io-1/serde_json-1.0.1/src/de.rs",
        "/rustc/0123abcd/library/core/src/slice/index.rs",
        "/somewhere/generated.rs",
        "/",
        "/src",
        "//src/a/./b/",
        "/src/./thing/src/../a.rs",
        "/root/srcx//.",
        "a//./b/",
        "a\\b",
        "",
        "/x/src/🧶.rs",
        "/./",
        "/../src/x.rs",
    ] {
        let shown = exact_cli::public_location(file);
        assert_eq!(panic::public_location(file), shown, "{file}");
        cases.push(serde_json::json!([
            4,
            file,
            "",
            false,
            0,
            0,
            shown.as_bytes()
        ]));
    }
    for (tag, message, location, line, col) in [
        (0, "panic", None, 0, 0),
        (0, "line\nbreak", Some(""), 0, 0),
        (0, "0", Some("x:1:2"), 0, 0),
        (1, "boom 7", Some("cli/tests/panic.rs"), 13, 46),
        (1, "é", Some("/p/src/f.rs"), u32::MAX, 0),
        (1, "payload", None, 0, 0),
        (2, "ignored", Some("/tmp/loc"), 30, 44),
        (2, "", None, 0, 0),
        (3, "stdout", Some("out of space"), 0, 0),
        (3, "stderr", Some(""), 0, 0),
    ] {
        let path = location.unwrap_or_default();
        let shown = location.map(|s| format!("{}:{line}:{col}", exact_cli::public_location(s)));
        let wanted = match tag {
            0 => exact_cli::internal(message, location),
            1 => exact_cli::internal(message, shown.as_deref()),
            2 => exact_cli::internal("a panic without a message", shown.as_deref()),
            _ => exact_cli::output_failed(message, path),
        };
        if tag == 0 {
            assert_eq!(panic::internal(message, location), wanted)
        }
        if tag == 3 {
            assert_eq!(panic::output_failed(message, path), wanted)
        }
        let packet = record(&wanted);
        let mut dst = vec![0; packet.len()];
        assert_eq!(
            bridge::library::xcli_process_record(
                tag,
                message.as_bytes(),
                path.as_bytes(),
                location.is_some(),
                line,
                col,
                &mut dst
            )
            .unwrap() as usize,
            packet.len()
        );
        assert_eq!(dst, packet);
        cases.push(serde_json::json!([
            tag,
            message,
            path,
            location.is_some(),
            line,
            col,
            packet
        ]));
    }
    let mut seed = 0x9431a10du32;
    for i in 0..100000 {
        let mut path = String::new();
        for _ in 0..(i % 20) {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            path.push_str(["/", "//", ".", "..", "src", "a", "🔎", "\\"][(seed >> 29) as usize]);
        }
        assert_eq!(
            exact_cli::public_location(&path),
            panic::public_location(&path),
            "{path}"
        );
    }
    std::io::stdout()
        .write_all(&serde_json::to_vec(&cases).unwrap())
        .unwrap();
}
