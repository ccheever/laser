use super::{driver, hex, io, refuse, Result};
use serde_json::Value;
include!("reference_app.rs");

fn compare(s: &[u8]) -> bool {
    let expected = reference(s).map_err(|e| (e.code, e.reason, e.remedy));
    let actual = driver::enrollment(s)
        .and_then(|(migrated, row)| {
            if migrated { Ok(None) } else { driver::stamp(s, &row).map(Some) }
        })
        .map_err(|e| (e.code, e.reason, e.remedy));
    assert_eq!(actual, expected, "input {:?}", &s[..s.len().min(256)]);
    actual.is_ok()
}

pub fn random(i: u64, hash: &str, seq: u64) -> bool {
    let key = if seq & 1 == 0 { "toolchain" } else { r"toolch\u0061in" };
    let tail = match i % 16 {
        0 => return compare(b"[0,{\"toolchain\":1}]"),
        1 => return compare(b"{\"toolchainTrustMigrated\":null}"),
        2 => return compare(b"{\"other\":\"\xff\"}"),
        3 => r#","toolchainTrustMigrated":true"#,
        4 => r#","toolchainTrustMigrated":"true""#,
        5 => r#","toolchainTrustMigrated":null,"toolchainTrustMigr\u0061ted":false"#,
        6 => r#","toolchainTrustMigrated":false,"toolchainTrustMigrated":true"#,
        7 => r#","toolchain":null"#,
        8 => r#","nested":[{"toolchain":"x","toolchainTrustMigrated":true}]"#,
        9 => r#","a":-0,"z":0.6,"a":1e-7"#,
        10 => r#","é":["\ud83d\ude89",true,false]"#,
        11 => r#","toolchainTrustMigrated":[] "#,
        12 => r#","toolchain":"sha256:""#,
        13 => r#","x":1e999"#,
        _ => "",
    };
    let end = if i % 113 == 0 { "x" } else { "  \n" };
    let data = format!(r#" {{"z":{seq},"toolchain":0,"{key}":"sha256:{hash}"{tail}}}{end}"#);
    compare(data.as_bytes())
}

pub fn boundaries() {
    let prefix = format!(r#"{{"toolchain":"sha256:{}","x":""#, "a".repeat(64));
    let empty = format!("{prefix}\"}}");
    let overhead = reference(empty.as_bytes()).unwrap().unwrap().len();
    for n in (1_048_576 - overhead - 1)..=(1_048_576 - overhead + 1) {
        let s = format!("{prefix}{}\"}}", "a".repeat(n));
        assert_eq!(compare(s.as_bytes()), n + overhead <= 1_048_576);
    }
}
