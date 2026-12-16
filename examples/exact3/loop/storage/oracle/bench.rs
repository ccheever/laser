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
    let rounds = std::env::args()
        .nth(2)
        .map_or(1_000_000, |v| v.parse::<usize>().unwrap());
    for i in 0..rounds {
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
        use std::os::unix::ffi::OsStrExt;
        let mut raw = bytes.to_vec();
        raw.extend_from_slice(cmd.units[0].as_bytes());
        let path = std::path::Path::new(std::ffi::OsStr::from_bytes(&raw));
        let n = lo_storage_debug(0, &raw, &mut dst).unwrap() as usize;
        assert_eq!(&dst[..n], format!("{path:?}").as_bytes(), "{i}: {raw:?}");
        let lock = path.join("exact-hourly.lock");
        let n = lo_storage_route(1, &raw, &[], &[], &[], &mut dst).unwrap() as usize;
        assert_eq!(&dst[1..n], lock.as_os_str().as_bytes(), "{i}: {raw:?}");
        raw.retain(|b| *b != 0);
        let name = std::ffi::CString::new(raw.clone()).unwrap();
        let n = lo_storage_debug(1, &raw, &mut dst).unwrap() as usize;
        assert_eq!(&dst[..n], format!("{name:?}").as_bytes(), "{i}: {raw:?}");
        let mut state = [0; 64];
        state[0] = 20;
        state[4] = if i % 2 == 0 { 46 } else { 55 };
        state[8] = raw.len() as u64;
        let mut payload = [0; 512];
        let n = lo_storage_report(&state, &raw, &mut [0; 5], &mut payload).unwrap() as usize;
        let n = lo_storage_debug(2, &payload[..n], &mut dst).unwrap() as usize;
        assert_eq!(
            &dst[..n],
            format!("{:?}", [name]).as_bytes(),
            "{i}: {raw:?}"
        );
        let n = lo_storage_log_name(2, cmd.units[0].as_bytes(), &mut dst).unwrap() as usize;
        assert_eq!(&dst[..n], format!("{}.json", cmd.units[0]).as_bytes());
        let sec = (next() as u64) << 16 | i as u64;
        let ns = next() as u32 % 1_000_000_000;
        let before = i % 2 == 0;
        let mut r = [0; 6];
        assert_eq!(lo_storage_time(before, sec, ns, &mut r).unwrap(), 0);
        let t = (i128::from(sec) * 1_000_000_000 + i128::from(ns)) * if before { -1 } else { 1 };
        assert_eq!(r[1], (t.div_euclid(1_000_000_000) + (1i128 << 63)) as u64);
        assert_eq!(r[5], t.rem_euclid(1_000_000_000) as u64);
        // At a large virtual length, use valid UTF-8 windows around the two cuts.
        let len = match i % 4 {
            0 => i as u64,
            1 => 16_777_216 + i as u64,
            2 => u32::MAX as u64 + next() as u64,
            _ => (next() as u64) << 27,
        };
        let mut plan = [0; 4];
        let mut notice = [0; 64];
        let k = lo_storage_segments(len, &[], &[], &mut plan, &mut notice).unwrap();
        if len <= 16_777_216 {
            assert_eq!((k, plan), (0, [len, 0, len, 0]));
        } else {
            let base = len - 12_582_912;
            assert_eq!((k, plan), (1, [4_194_301, 4, base, 64]));
            let first = ["abcd", "xxxλ", "xxλ", "x中", "🚀"][next() % 5];
            let last = ["🚀", "a🚀", "λ", "xyz", "中"][next() % 5].repeat(64);
            let head = 4_194_301 + first.floor_char_boundary(3) as u64;
            let mut tail = base;
            loop {
                let msg = format!("\n... {} bytes dropped ...\n", tail - head);
                let end = base + last.ceil_char_boundary(msg.len()) as u64;
                if end == tail {
                    assert_eq!(
                        lo_storage_segments(
                            len,
                            &first.as_bytes()[..4],
                            &last.as_bytes()[..64],
                            &mut plan,
                            &mut notice
                        )
                        .unwrap(),
                        2
                    );
                    assert_eq!(&notice[..msg.len()], msg.as_bytes());
                    assert_eq!(&plan[..3], &[head, msg.len() as u64, tail]);
                    break;
                }
                tail = end;
            }
        }
        // Feed one directory result to the same operation used by the host.
        raw.retain(|b| *b != b'/');
        match i % 4 {
            0 => raw.extend_from_slice(b".log"),
            1 => raw = b".log".to_vec(),
            2 => raw = b".exact-hourly-logs".to_vec(),
            _ => {}
        }
        if raw.is_empty() {
            raw.push(b'x')
        }
        let path = std::path::Path::new(std::ffi::OsStr::from_bytes(&raw));
        let ext = path.extension() == Some(std::ffi::OsStr::new("log"));
        let marker = raw == b".exact-hourly-logs";
        raw.push(0);
        let mut s = [0; 64];
        s[0] = 7;
        s[1] = 1;
        s[3] = 1;
        s[4] = 122;
        s[16] = 6;
        s[50] = 1;
        let n = raw.len() as u64;
        let op = lo_storage_step(
            1,
            6,
            &2u64.to_le_bytes(),
            &mut s,
            &mut raw,
            &[1, 0, 0, 0, 1, n],
        )
        .unwrap();
        assert_eq!(
            (op, s[4], s[23]),
            if ext {
                (6, 123, 0)
            } else {
                (7, 122, u64::from(!marker))
            }
        );
        let code = lo_storage_failure_log(&bytes, b"", &mut dst).unwrap();
        assert_eq!(
            code == u32::MAX,
            std::str::from_utf8(&bytes).is_err(),
            "{i} {bytes:?}"
        );
    }
    println!("{rounds}");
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
