// The driver includes the exact private Rust bodies and the generated K binding.
use std::hint::black_box;
use std::time::Instant;
include!("reference.rs");
include!("abi/storage.rs");

#[derive(Default)]
struct Command {
    status: String,
    command: String,
    units: Vec<String>,
}

fn k_log(log: &str, prefix: &str) -> String {
    let mut dst = vec![0; 32000];
    let n = lo_storage_failure_log(log.as_bytes(), prefix.as_bytes(), &mut dst).unwrap();
    assert!(n <= 32000);
    dst.truncate(n as usize);
    String::from_utf8(dst).unwrap()
}

fn generate() {
    let mut seed = 147u64;
    let mut next = || {
        seed = seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (seed >> 32) as usize
    };
    let parts = [
        "%",
        "/",
        ".",
        "a",
        "🚀",
        "λ",
        "error:",
        "test ",
        " ... FAILED",
        "\n",
        "\r\n",
        "panicked at",
        "fatal:",
        "(fail)",
        "\"level\":\"error\"",
        "\0",
    ];
    let mut dst = [0; 32000];
    for i in 0..1_000_000 {
        let mut s = String::new();
        for _ in 0..next() % 14 {
            let v = next();
            if v % 3 == 0 {
                s.push(char::from((v >> 8) as u8));
            } else {
                s.push_str(parts[v % parts.len()]);
            }
        }
        let status = match next() % 8 {
            0 => "failed",
            1 => "timed-out",
            _ => &s,
        };
        let cmd = Command {
            units: vec![s.clone()],
            status: status.into(),
            ..Command::default()
        };
        assert_eq!(
            lo_storage_failed(status.as_bytes()).unwrap(),
            failed(&cmd),
            "{i} {status:?}"
        );
        let expected = filename(&cmd);
        let size = if i % 2 == 0 {
            next() % (expected.len() + 1)
        } else {
            expected.len()
        };
        let n = lo_storage_filename(1, s.as_bytes(), &mut dst[..size]).unwrap() as usize;
        assert_eq!(expected.len(), n, "{i} {s:?}");
        if n <= size {
            assert_eq!(&dst[..n], expected.as_bytes(), "{i} {s:?}");
        }
        let prefix = parts[next() % parts.len()];
        let log = if i % 4096 == 0 {
            format!("{s}\n{}", "é".repeat(8001))
        } else {
            s
        };
        let got =
            lo_storage_failure_log(log.as_bytes(), prefix.as_bytes(), &mut dst).unwrap() as usize;
        assert_eq!(
            &dst[..got],
            failure_log(&log, prefix).as_bytes(),
            "{i} {log:?}"
        );
        let bytes = [next() as u8, next() as u8, next() as u8];
        let code = lo_storage_failure_log(&bytes, b"", &mut dst).unwrap();
        assert_eq!(
            code == u32::MAX,
            std::str::from_utf8(&bytes).is_err(),
            "{i} {bytes:?}"
        );
    }
    println!("1000000");
}
fn main() {
    let arm = std::env::args().nth(1).unwrap();
    if arm == "generate" {
        return generate();
    }
    let data = "later case passed\n".repeat(438);
    let prefix = "build-prepare: ";
    let answer = format!("{prefix}{data}");
    let f: fn(&str, &str) -> String = if arm == "k" { k_log } else { failure_log };
    let start = Instant::now();
    for _ in 0..2000 {
        let got = f(black_box(&data), black_box(prefix));
        assert_eq!(got, answer);
    }
    println!("{}", start.elapsed().as_nanos());
}
