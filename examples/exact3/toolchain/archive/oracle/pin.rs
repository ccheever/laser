use super::*;
use serde_json::Value;
fn compare(m: Value, emit: bool) -> bool {
    let answer = |r: Result<String>| r.map_err(|e| (e.code, e.reason, e.remedy));
    let expected = answer(pin_from(&m));
    assert_eq!(answer(driver::pin(&m)), expected, "{m}");
    if emit {
        let fields = m
            .as_object()
            .into_iter()
            .flatten()
            .map(|(k, v)| (k, v.as_str()))
            .collect::<Vec<_>>();
        let (valid, text) = match &expected {
            Ok(hash) => (true, hash),
            Err((code, why, remedy)) => {
                assert_eq!(*code, "toolchain.pin-invalid");
                assert!(remedy.is_none());
                (false, why)
            }
        };
        println!("{}", json!(["pin", fields, valid, text]));
    }
    expected.is_ok()
}
pub fn fixed() {
    let tag = format!("sha256:{}", "a".repeat(64));
    for v in [
        Value::Null,
        json!(true),
        json!(1),
        json!([]),
        json!({}),
        json!(tag),
        json!([tag.clone()]),
        json!({"nested":{"toolchain":tag}}),
        json!({"toolChain":tag}),
        json!({"toolchain0":tag}),
        json!({"toolchain":null}),
        json!({"toolchain":123}),
        json!({"toolchain":false}),
        json!({"toolchain":{}}),
        json!({"toolchain":[tag.clone()]}),
        json!({"":0,"a":"b","toolchain":tag,"z":12}),
        json!({"toolchain":tag,"toolchain-":false}),
    ] {
        compare(v, true);
    }
    for prefix in [
        "sha256:", "SHA256:", "sha255:", "sha256=", "", "sha256: ", "å:",
    ] {
        for n in [0, 1, 63, 64, 65] {
            compare(
                json!({"toolchain":format!("{prefix}{}","f".repeat(n))}),
                true,
            );
        }
    }
    for byte in ["0", "9", "a", "f", "g", "F", "A", ":", "\n", " ", "\0", "λ"] {
        compare(
            json!({"toolchain":format!("sha256:{}{byte}","a".repeat(63))}),
            true,
        );
    }
    for raw in [
        format!(r#"{{"toolchain":null,"toolchain":"{tag}"}}"#),
        format!(r#"{{"toolchain":"{tag}","toolchain":false}}"#),
        format!(r#"{{"toolch\u0061in":"{tag}"}}"#),
    ] {
        compare(serde_json::from_str(&raw).unwrap(), true);
    }
}
pub fn random(next: &mut impl FnMut() -> u64) -> bool {
    let mut tag = format!("sha256:{:064x}", next());
    let field = match next() % 9 {
        0 => Value::Null,
        1 => json!(true),
        2 => json!([tag]),
        3 => {
            tag.pop();
            json!(tag)
        }
        4 => json!(format!("{tag}a")),
        5 => {
            let i = (next() % 71) as usize;
            tag.replace_range(i..i + 1, "Z");
            json!(tag)
        }
        _ => json!(tag),
    };
    let mut map = serde_json::Map::new();
    map.insert("a".into(), json!(next()));
    map.insert(
        if next() % 5 == 0 {
            "wrong".into()
        } else {
            "toolchain".into()
        },
        field,
    );
    map.insert("π".into(), json!("extra"));
    compare(Value::Object(map), false)
}
