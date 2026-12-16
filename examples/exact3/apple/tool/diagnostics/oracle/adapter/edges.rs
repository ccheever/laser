// Full-size inputs through the public API of the overlaid crate, each
// compared with what the unmodified Rust computes from the same bytes:
// String::from_utf8_lossy and str::trim for child output, sha2 for an
// artifact. The emitter writes a pattern whose multibyte scalars and
// invalid bytes fall across K's piece boundaries.
use exact_apple_tool as tool;
use sha2::{Digest, Sha256};
use std::io::Write;

const PATTERN: &[u8] = b"ab\xe2\x82\xac\xff \xf0\x9f\x9a\x80\xe2\x82\n";

fn pattern(n: usize) -> Vec<u8> {
    PATTERN.iter().copied().cycle().take(n).collect()
}

fn main() {
    let args: Vec<_> = std::env::args().collect();
    match args.get(1).map(String::as_str) {
        Some("emit") => {
            let n: usize = args[2].parse().unwrap();
            let fd = if args[3] == "err" { 2 } else { 1 };
            let data = pattern(n);
            let mut sink: Box<dyn Write> = if fd == 1 {
                Box::new(std::io::stdout().lock())
            } else {
                Box::new(std::io::stderr().lock())
            };
            sink.write_all(b"  \t").unwrap();
            sink.write_all(&data).unwrap();
            sink.write_all(b"\n\x0b ").unwrap();
            sink.flush().unwrap();
            std::process::exit(if args[4] == "fail" { 1 } else { 0 });
        }
        Some("capture") => {
            // capture SIZE out|err ok|fail
            let size: usize = args[2].parse().unwrap();
            let emit: Vec<String> = ["emit", &args[2], &args[3], &args[4]].map(String::from).into();
            let mut raw = b"  \t".to_vec();
            raw.extend(pattern(size));
            raw.extend(b"\n\x0b ");
            let text = String::from_utf8_lossy(&raw);
            let result = tool::run(&args[0], &emit);
            match (args[3].as_str(), args[4].as_str()) {
                ("out", "ok") => assert!(result.unwrap() == text.trim(), "trimmed stdout"),
                (stream, "fail") => {
                    let (out, err) = if stream == "out" { (&*text, "") } else { ("", &*text) };
                    let want = format!(
                        "{} {} refused (exit status: 1):\n{}\n{}",
                        args[0],
                        emit.join(" "),
                        out,
                        err
                    );
                    match result {
                        Err(tool::Failure::Internal(m)) => assert!(m == want, "refusal text"),
                        other => panic!("expected an internal refusal, got {}", other.is_ok()),
                    }
                }
                _ => unreachable!(),
            }
            println!("capture {size} {} {} matched", args[3], args[4]);
        }
        Some("file") => {
            // A sparse file with the pattern at both sides of every K
            // window and at the end, hashed as Rust reads it.
            let size = args[2].parse::<u64>().unwrap();
            let path = tool::root().join("target/diagnostic-sparse");
            {
                use std::io::{Seek, SeekFrom};
                let mut f = std::fs::File::create(&path).unwrap();
                f.set_len(size).unwrap();
                let piece = 1u64 << 28;
                let mut marks: Vec<u64> = (1..=size / piece).map(|k| k * piece).collect();
                marks.push(size);
                for at in marks {
                    let start = at.saturating_sub(7);
                    let n = (size - start).min(14) as usize;
                    f.seek(SeekFrom::Start(start)).unwrap();
                    f.write_all(&pattern(n)).unwrap();
                }
            }
            let result = tool::artifact(&path);
            let mut hash = Sha256::new();
            {
                use std::io::Read;
                let mut f = std::fs::File::open(&path).unwrap();
                let mut buf = vec![0u8; 1 << 24];
                loop {
                    let n = f.read(&mut buf).unwrap();
                    if n == 0 {
                        break;
                    }
                    hash.update(&buf[..n]);
                }
            }
            let revision = format!("sha256:{:x}", hash.finalize());
            std::fs::remove_file(path).unwrap();
            let a = result.unwrap();
            assert_eq!(a.bytes, size);
            assert_eq!(a.revision, revision);
            assert_eq!(a.path, "target/diagnostic-sparse");
            println!("artifact {size} matched");
        }
        Some("envelope") => {
            // A failure message through the public envelope: Rust renders any
            // size; K refuses one above its reader's limit (README, Limits).
            let size: usize = args[2].parse().unwrap();
            let message = "\u{e9}".repeat(size / 2) + &"a".repeat(size % 2);
            let e = tool::envelope("test", std::time::Instant::now(), Err(tool::Failure::Internal(message.clone())));
            let text = serde_json::to_string(&e).unwrap();
            let refusal = "text exceeds the 1073741822-byte limit of the diagnostics envelope";
            if size <= 1073741822 {
                assert!(text.contains(&message) && !text.contains(refusal), "envelope message");
                println!("envelope {size} matched");
            } else {
                assert!(text.contains(refusal) && text.len() < 4096, "envelope refusal");
                println!("envelope {size} refused at the stated limit");
            }
        }
        _ => unreachable!(),
    }
}
