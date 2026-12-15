use base64::{engine::general_purpose::STANDARD, Engine};
use serde_json::Value;
use sha2::{Digest, Sha256};

include!(concat!(env!("TMPDIR"), "/build/fs.rs"));
#[link(name = "kfilesystem", kind = "static")]
unsafe extern "C" {}

#[allow(dead_code)]
mod stock {
    include!(concat!(env!("RUST_TREE"), "/filesystem/src/main.rs"));
    pub fn index(s: &[u8]) -> io::Result<Vec<String>> {
        indexed_blobs(s)
    }
    pub fn decode(s: &str) -> io::Result<Vec<u8>> {
        bytes(&json!({"bytes":s}))
    }
    pub fn digest(s: &str) -> bool {
        digest_name(s)
    }
}

fn projection(value: &mut Value) {
    match value {
        Value::Array(xs) => xs.iter_mut().for_each(projection),
        Value::Object(map) => map.values_mut().for_each(projection),
        Value::Number(n) if !n.is_u64() => *value = Value::Bool(false),
        _ => {}
    }
}

struct Generate(u64);
impl Generate {
    fn next(&mut self) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 as usize
    }
    fn alter(&mut self, data: &mut Vec<u8>, tag: u8) {
        let i = self.next() % (data.len() + 1);
        match self.next() % 5 {
            0 => data.truncate(i),
            1 if i < data.len() => {
                data.remove(i);
            }
            2 if i < data.len() => data[i] = tag,
            _ => data.insert(i, tag),
        }
    }
    fn document(&mut self, i: usize, n: usize) -> Vec<u8> {
        let atoms = [
            r#""\ud801\udc00""#,
            "null",
            "-0",
            "0e1",
            "false",
            "true",
            "-12.3e+99",
            "18446744073709551615",
            "18446744073709551616",
            "1e9999",
            r#""\t\n\r\"\u00ff""#,
            r#""\uDC00""#,
            r#""\u+012""#,
            "[]",
            "{}",
            r#""ß日""#,
            r#""""#,
            "1.0",
            "0",
            "1e-9999",
        ];
        let a = atoms[self.next() % atoms.len()];
        let b = atoms[self.next() % atoms.len()];
        let v = self.next();
        let mut bytes = match i % 11 {
            0 => format!(r#"{{"op":{a},"path":[{b},{v}],"\u006fp":{b}}}"#),
            1 => format!("{}{}{}", "[".repeat(n), a, "]".repeat(n)),
            2 => format!("{{\n \"a\": {a},\r\n \"b\": {b} }}"),
            3 => format!(
                r#"{{"root":"{}","quota":{v},"files":{{"k":{a}}}}}"#,
                "x".repeat(n)
            ),
            4 => format!("{v}.{}e-{}", v, n),
            5 => format!(r#"["\u{:04x}",{a}]"#, v & 65535),
            6 => format!(r#"{{"x":{{"x":{b}}},"x":{{"y":{a}}}}}"#),
            7 => format!("{a} {b}"),
            8 => format!("\"{v}{}z\"", (i % 32) as u8 as char),
            9 => format!("[{},\n{}]", a, b),
            _ => format!("{a}"),
        }
        .into_bytes();
        if self.next() % 2 == 0 {
            self.alter(&mut bytes, (i / 11) as u8);
        }
        bytes
    }
}

fn main() {
    let mut rng = Generate(1030002);
    let mut work = vec![0u8; 65536];
    let token = "b".repeat(48);
    let mut count = 0;
    let mut errors = [0usize; 3];
    for i in 0..1_000_000 {
        let n = match i % 17 {
            0..=11 => [0, 1, 2, 31, 32, 47, 48, 63, 64, 127, 128, 129][i % 17],
            12 if i % 1024 == 0 => 1024,
            _ => rng.next() % 160,
        };
        let doc = rng.document(i, n);
        let q = ffi::fs_examine(0, &doc, &[], &mut work)
            .unwrap_or_else(|e| panic!("{i} {doc:?} {e:?}"));
        let got = &work[q.a as usize..][..q.b as usize];
        match serde_json::from_slice::<Value>(&doc) {
            Ok(mut value) => {
                projection(&mut value);
                assert_eq!(q.err, 0, "json {i} {doc:?}");
                assert_eq!(got, serde_json::to_vec(&value).unwrap(), "json {i} {doc:?}");
            }
            Err(e) => {
                errors[0] += 1;
                assert_eq!(q.err, 10002, "json {i} {doc:?}");
                assert_eq!(
                    (q.detail <= 19, q.c as usize, q.d as usize),
                    (e.is_eof(), e.line(), e.column()),
                    "json {i} {doc:?} {e}"
                );
                assert_eq!(
                    std::str::from_utf8(got).unwrap(),
                    e.to_string().split(" at line ").next().unwrap(),
                    "json {i} {doc:?}"
                );
            }
        }
        let hash = format!("{:064x}", rng.next());
        let mut index = match i % 5 {
            0 => doc,
            1 => br#"{"assets":[]}"#.to_vec(),
            2 => format!(r#"{{"assets":[{{"sha256":"{}"}}]}}"#, "a".repeat(n)).into_bytes(),
            _ => format!(r#"{{"assets":[{{"sha256":"{hash}"}},{{"sha256":"{hash}"}}]}}"#)
                .into_bytes(),
        };
        if rng.next() % 2 == 0 {
            rng.alter(&mut index, i as u8);
        }
        let q = ffi::fs_examine(1, &index, &[], &mut work)
            .unwrap_or_else(|e| panic!("{i} {index:?} {e:?}"));
        match stock::index(&index) {
            Ok(names) => {
                assert_eq!(q.err, 0, "index {i} {index:?}");
                assert_eq!(
                    &work[q.a as usize..][..q.b as usize],
                    names.concat().as_bytes(),
                    "index {i} {index:?}"
                );
            }
            Err(e) => {
                errors[1] += 1;
                assert_eq!(q.err, 10040, "index {i} {index:?} {e}");
            }
        }
        let mut raw = match i % 9 {
            0 => format!("{}{:020}", token, rng.next()).into_bytes(),
            1 => format!("{:032x}/{}", rng.next(), rng.next()).into_bytes(),
            2 => b".EXACT/x/Y/.LoCk".to_vec(),
            3 => b".exact//u/exact.json".to_vec(),
            4 => vec![b'F'; n],
            5 => hash.into_bytes(),
            6 => b"a/../b".to_vec(),
            7 => b".exact/q/q/EXACT.JSON".to_vec(),
            _ => (0..n).map(|_| rng.next() as u8).collect(),
        };
        if rng.next() % 2 == 0 {
            rng.alter(&mut raw, (i / 9) as u8);
        }
        let q = ffi::fs_examine(2, &raw, token.as_bytes(), &mut work).unwrap();
        assert_eq!(q.err, 0);
        let text = std::str::from_utf8(&raw);
        assert_eq!(q.a != 0, text.is_ok(), "UTF-8 {i} {raw:?}");
        {
            // Validate the original byte sequence above, then supply a
            // valid str to the predicates even on invalid UTF-8 iterations.
            let valid_path = String::from_utf8_lossy(&raw);
            let path = valid_path.as_ref();
            let q = if text.is_ok() {
                q
            } else {
                ffi::fs_examine(2, path.as_bytes(), token.as_bytes(), &mut work).unwrap()
            };
            assert_eq!(q.err, 0);
            let parts: Vec<_> = path.split('/').collect();
            let relative = parts
                .iter()
                .all(|p| !matches!(*p, "" | "." | "..") && !p.contains(['\\', '\0']));
            let generation = path.split_once('/').is_some_and(|(x, y)| {
                x.len() == 32
                    && x.bytes().all(|b| b.is_ascii_hexdigit())
                    && !y.is_empty()
                    && y.bytes().all(|b| b.is_ascii_digit())
            });
            let blocked = parts.len() == 4
                && parts[0].eq_ignore_ascii_case(".exact")
                && [".lock", "exact.json"]
                    .iter()
                    .any(|k| parts[3].eq_ignore_ascii_case(k));
            let valid = path.len() == 48 && path.bytes().all(|b| b.is_ascii_hexdigit());
            let prior = path
                .strip_prefix(&token)
                .filter(|n| n.len() == 20 && n.bytes().all(|b| b.is_ascii_digit()))
                .and_then(|n| n.parse::<u64>().ok())
                .filter(|n| *n >= 68)
                .unwrap_or(0);
            assert_eq!(
                (q.b != 0, q.c != 0, q.d != 0, q.detail, q.limit),
                (
                    relative,
                    generation,
                    blocked,
                    valid as u32 + 2 * stock::digest(path) as u32,
                    prior
                ),
                "path {i} {raw:?}"
            );
        }
        let encoded = STANDARD.encode(&raw);
        let q = ffi::fs_examine(4, &raw, &[], &mut work).unwrap();
        assert_eq!(
            &work[q.a as usize..][..q.b as usize],
            encoded.as_bytes(),
            "encode {i} {raw:?}"
        );
        let mut sample = encoded.into_bytes();
        if rng.next() % 2 == 0 {
            rng.alter(&mut sample, i as u8);
        }
        let q = ffi::fs_examine(3, &sample, &[], &mut work).unwrap();
        let expected = match std::str::from_utf8(&sample) {
            Ok(s) => stock::decode(s).ok(),
            Err(_) => STANDARD.decode(&sample).ok(),
        };
        if expected.is_none() {
            errors[2] += 1;
        }
        assert_eq!(
            q.err,
            if expected.is_some() { 0 } else { 10003 },
            "decode {i} {sample:?}"
        );
        if let Some(decoded) = expected {
            assert_eq!(
                &work[q.a as usize..][..q.b as usize],
                decoded,
                "decode {i} {sample:?}"
            );
        }
        let q = ffi::fs_examine(5, &raw, &[], &mut work).unwrap();
        assert_eq!(
            &work[q.a as usize..][..q.b as usize],
            format!("{:x}", Sha256::digest(&raw)).as_bytes(),
            "hash {i} {raw:?}"
        );
        count += 1;
    }
    println!("{count} generated inputs per entry, JSON/index/base64 refusals {errors:?}");
}
