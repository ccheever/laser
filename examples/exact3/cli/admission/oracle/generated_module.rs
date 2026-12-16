#![allow(dead_code)]
mod k {
    include!(env!("XCLI_BINDINGS"));
}
use serde_json::{json, Value};
include!("manifest.rs");
fn main() {
    let mut seed = 0x8987cc3f51e29168u64;
    let mut next = || {
        seed = seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (seed >> 32) as u32
    };
    let mut tape = [0; 2048];
    let mut canon = [0; 2048];
    let mut stage = [0; 2048];
    let mut out = [0; 4096];
    let mut counts = [0u32; 3];
    let mut retries = 0;
    for i in 0..1_000_000u32 {
        let n = next();
        let package = format!("local/item{n}-v{i}");
        let other = format!("{package}x");
        let name = format!("🌐\\\n\"{n}\0à");
        let value = match n % 14 {
            0 => Value::Null,
            1 => json!(true),
            2 => json!(n),
            3 => json!(name),
            4 => json!([package, other]),
            5 => json!({package.clone():null}),
            6 => json!([[package],{package.clone():true},other]),
            7 => json!({other.clone():package,"builtin":"test"}),
            8 => json!({}),
            9 => json!([]),
            10 => json!([other]),
            11 => json!([false, 1, null, name, package]),
            12 => json!({"z":{},"a":[]}),
            _ => json!([{"packages":package}]),
        };
        let mut raw = match next() % 11 {
            0 => value.to_string(),
            1 => json!({name:value,"packages.":other}).to_string(),
            2 => format!(r#"{{"packages": ["{package}"], "packages": {value}}}"#),
            _ => json!({"a":i,"packages":value,"z":[n,name]}).to_string(),
        };
        if i % 3 == 0 {
            raw = raw.replace("packages", r#"pac\u006bages"#)
        }
        if i % 5 == 0 {
            raw = raw.replace("local/", r#"loc\u0061l\/"#)
        }
        if i % 7 == 0 {
            raw.truncate(raw.floor_char_boundary(next() as usize % raw.len()))
        }
        if i % 29 == 0 {
            raw.push('!')
        }
        if i % 31 == 0 {
            raw.insert_str(0, " \n\t\r\n");
        }
        let result = manifest(raw.as_bytes(), &package);
        let syntax = k::xcli_module_syntax(raw.as_bytes(), &mut [0], &mut out).unwrap();
        match &result {
            Err(msg) if msg.starts_with("app.json: ") => {
                let detail = &msg.as_bytes()[10..];
                assert_eq!(syntax, detail.len() as i64, "{i}: {raw}");
                assert_eq!(&out[..detail.len()], detail, "{i}: {raw}");
            }
            _ => assert_eq!(syntax, 0, "{i}: {raw}"),
        }
        let (kind, expected) = match result {
            Ok(s) => (1, s),
            Err(s) if s.starts_with("app.json: ") => (0, String::new()),
            Err(s) => (2, s),
        };
        let len = if kind == 0 { 0 } else { 4 + expected.len() };
        if len > 0 && i % 13 == 0 {
            let n = k::xcli_module_manifest(
                raw.as_bytes(),
                package.as_bytes(),
                &mut tape,
                &mut canon,
                &mut stage,
                &mut out[..len - 1],
            )
            .unwrap();
            assert_eq!(n, -1, "{i}: {raw}");
            retries += 1;
        }
        let n = k::xcli_module_manifest(
            raw.as_bytes(),
            package.as_bytes(),
            &mut tape,
            &mut canon,
            &mut stage,
            &mut out,
        )
        .unwrap();
        assert_eq!(n, len as i64, "{i}: {raw}");
        if kind != 0 {
            assert_eq!(&out[..4], &(kind as u32).to_le_bytes(), "{i}: {raw}");
            assert_eq!(&out[4..len], expected.as_bytes(), "{i}: {raw}");
        }
        counts[kind] += 1;
    }
    println!("{}", json!({"counts":counts,"retries":retries}));
}
