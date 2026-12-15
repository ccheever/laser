mod export_reference;
use export_reference as r;
use serde_json::Value;

fn oracle(mode: u32, raw: &[u8], query: &str) -> Result<Option<String>, String> {
    let value: Value = serde_json::from_slice(raw).map_err(|e| e.to_string())?;
    Ok(match mode {
        0 => r::export(&value, query).map(str::to_owned),
        1 => r::sub(&value, query),
        2 => Some(r::package_entry(&value)),
        3 => r::package_subpath(&value, query),
        _ => panic!(),
    })
}

#[cfg(not(sweep))]
fn main() {
    fn hex(bytes: &[u8]) -> String {
        if bytes.is_empty() {
            return "-".to_owned();
        }
        bytes.iter().map(|b| format!("{b:02x}")).collect()
    }
    let mut cases = Vec::new();
    for query in ["", "button"] {
        cases.push((1, br#""./ui.contract""#.to_vec(), query));
    }
    let map=br#"{".":{"contract":"./index.contract","default":"./index.js"},"./button":"./src/button.contract"}"#;
    for query in ["", "button", "card"] {
        cases.push((1, map.to_vec(), query));
    }
    cases.push((1, br#"{"default":"./a.contract"}"#.to_vec(), ""));
    for input in [
        r#"{"contract":2,"default":"ok"}"#,
        r#"{"default":"D","contract":{"default":"C"}}"#,
        r#"{"contract":{"contract":null},"default":{"contract":"D"}}"#,
        r#"{"contract":"x","./button":"y"}"#,
        r#"{"default":false}"#,
        r#"{"exports":{".":{"default":"./main.contract"},"./button":"./a"}}"#,
        r#"{"exports":"./a","exp\u006frts":"./last"}"#,
        r#"{"exports":{"default":"../x"}}"#,
        r#"{"exports":{".":"x","./button":null}}"#,
        r#"{"exports":"./"}"#,
        r#"{"exports":"\uD800\uDC00"}"#,
        r#"{"exports":"\n\r\u0000"}"#,
        r#"{"exports":"a","exports":null}"#,
        "{}",
        "[]",
        "null",
        r#""""#,
        "true",
        "false",
        "0",
        "-7",
        "1.1",
    ] {
        for (mode, query) in [(0, "."), (0, "./button"), (1, ""), (2, ""), (3, "button")] {
            cases.push((mode, input.as_bytes().to_vec(), query));
        }
    }
    for raw in [
        &b""[..],
        b"\n",
        b"[",
        b"{",
        b"\"",
        b"[\"a\"",
        b"{\"a\":",
        b"{\"a\" 1}",
        b"[0 1]",
        b"{\"a\":true \"b\":null}",
        b"tx",
        b"!",
        b"\"\\x\"",
        b"00",
        b"1e500",
        b"\"\xff\"",
        b"\"\n\"",
        b"{a}",
        b"\"\\uDC00\"",
        b"[1,]",
        b"1 x",
        b"\"\\ud800x\"",
        b"{\n\"a\":1,\n}",
        b"\r\n\tfalse\n  !",
        b"\"\\u+123\"",
    ] {
        cases.push((2, raw.to_vec(), ""));
    }
    cases.push((2, vec![b'['; 128], ""));
    for (mode, raw, query) in cases {
        let (tag, s) = match oracle(mode, &raw, query) {
            Ok(Some(s)) => (1, s),
            Ok(None) => (0, String::new()),
            Err(e) => (2, e),
        };
        println!(
            "{mode}\t{}\t{}\t{tag}\t{}",
            hex(&raw),
            hex(query.as_bytes()),
            hex(s.as_bytes())
        );
    }
}

#[cfg(sweep)]
extern crate self as cli_k;
#[cfg(sweep)]
#[path = "abi/exports.rs"]
mod bindings;
#[cfg(sweep)]
use bindings::{cli_namespace, cli_package_json, cli_package_target};
#[cfg(sweep)]
mod resolve_adapter;
#[cfg(sweep)]
mod resolve_fault;
#[cfg(sweep)]
fn skip(name: &str) -> bool {
    std::env::args().nth(1).as_deref() == Some(name)
}
#[cfg(sweep)]
fn main() {
    if let Some(entry) = std::env::args().nth(1) {
        let e = serde_json::json!({".":{"default":"./a","contract":"./b"},"./button":"./q"});
        let m = serde_json::json!({"exports":e});
        for (name, matched) in [
            (
                "export",
                resolve_fault::export(&e, ".") == r::export(&e, "."),
            ),
            (
                "entry",
                resolve_fault::entry(&e, "button") == r::sub(&e, "button"),
            ),
            (
                "package_entry",
                resolve_fault::package_entry(&m) == r::package_entry(&m),
            ),
            (
                "package_subpath",
                resolve_fault::package_subpath(&m, "button") == r::package_subpath(&m, "button"),
            ),
            (
                "namespace",
                resolve_fault::namespace("@s/q") == r::namespace("@s/q"),
            ),
        ] {
            if !matched && entry == name {
                println!("mismatch {name}");
                std::process::exit(7);
            }
            assert!(matched);
        }
        return;
    }
    let mut seed = 0xa98d5171u64;
    let mut next = |n: usize| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed as usize % n
    };
    let fields = [
        r#""./x""#,
        r#""a""#,
        r#""./\u00df\t""#,
        r#""./\uD83C\uDF10""#,
        r#""/\u0000""#,
        "0",
        "false",
        "null",
        r#""""#,
        "[]",
        "-1.0e-5",
        "1e309",
        r#"{"contract":"x","contract":null}"#,
    ];
    let mut nodes = Vec::new();
    let mut buf = Vec::new();
    let mut dst = Vec::new();
    let mut ok = 0;
    let mut errors = 0;
    let mut tested = 0;
    let mut missing = 0;
    while ok < 1_000_000 {
        let mut raw = fields[next(fields.len())].to_string();
        let sub = ["", "button", "é", "a/b", "./", "control\n", "💡", "missing"][next(8)];
        let mut depth = next(6);
        if tested % 8192 == 0 {
            depth = 126 + next(4);
        }
        for _ in 0..depth {
            raw = match next(7) {
                0 => format!(r#"{{"contract":{raw},"default":"D"}}"#),
                1 => format!(r#"{{"default":{raw},"contract":false}}"#),
                2 => format!(r#"{{"contract":0,"con\u0074ract":{raw}}}"#),
                3 => format!(r#"{{"default":{{"unknown":0}},"contract":{raw}}}"#),
                4 => format!(r#"{{"default":{raw}}}"#),
                5 => format!(r#"[null,{raw}]"#),
                _ => format!(r#"{{"default":"./x","default":{raw}}}"#),
            }
        }
        let key = if sub.is_empty() {
            ".".to_owned()
        } else {
            format!("./{sub}")
        };
        if next(2) == 0 {
            let k = serde_json::to_string(&key).unwrap();
            raw = format!(r#"{{"other":null,"./button":"old",{k}:{raw}}}"#);
        }
        if next(2) == 0 {
            raw = format!(r#"{{"exports":0,"exp\u006frts":{raw},"version":null}}"#);
        }
        let mut bytes = raw.into_bytes();
        if tested % 5 == 0 {
            bytes.insert(next(bytes.len() + 1), (tested / 5) as u8);
        }
        if tested % 43 == 0 {
            bytes.truncate(next(bytes.len() + 1));
        }
        nodes.resize(7 * (bytes.len() + 1), 0);
        buf.resize(bytes.len(), 0);
        dst.resize(bytes.len().max(128), 0);
        let mode = next(4) as u32;
        let query = if mode == 0 { &key } else { sub };
        let want = oracle(mode, &bytes, query);
        let n = cli_package_json(
            mode,
            &bytes,
            query.as_bytes(),
            &mut nodes,
            &mut buf,
            &mut dst,
        )
        .unwrap();
        let got = match n {
            -3 => Ok(None),
            n if n <= -10 => Err(std::str::from_utf8(&dst[..(-10 - n) as usize])
                .unwrap()
                .to_string()),
            n if n >= 0 => Ok(Some(
                std::str::from_utf8(&dst[..n as usize]).unwrap().to_string(),
            )),
            _ => panic!("{tested} {mode} {query:?} {bytes:?}: {n}"),
        };
        assert_eq!(got, want, "{tested} {mode} {query:?} {bytes:?}");
        tested += 1;
        if let Ok(value) = serde_json::from_slice::<Value>(&bytes) {
            use resolve_adapter as a;
            assert_eq!(
                a::export(&value, &key),
                r::export(&value, &key),
                "export {tested} {key:?} {bytes:?}"
            );
            assert_eq!(
                a::entry(&value, sub),
                r::sub(&value, sub),
                "entry {tested} {sub:?} {bytes:?}"
            );
            assert_eq!(
                a::package_entry(&value),
                r::package_entry(&value),
                "package {tested} {bytes:?}"
            );
            assert_eq!(
                a::package_subpath(&value, sub),
                r::package_subpath(&value, sub),
                "subpath {tested} {sub:?} {bytes:?}"
            );
            let name = format!("@{tested}/{sub}");
            assert_eq!(a::namespace(&name), r::namespace(&name));
            if want == Ok(None) {
                missing += 1;
            }
            ok += 1;
        } else {
            errors += 1;
        }
    }
    println!("seed a98d5171 documents {tested} values {ok} missing {missing} errors {errors}");
}
