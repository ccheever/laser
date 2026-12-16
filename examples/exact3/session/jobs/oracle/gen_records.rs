use crate::k;
use exact_session_host::{Record, StyleChange};
include!("record.rs");

pub fn compare(iterations: usize) -> (usize, usize, usize) {
    use serde_json::json;
    let mut seed = 0x70b5u64;
    let (mut style, mut token, mut refused) = (0, 0, 0);
    for i in 0..iterations {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let n = (seed >> 32) as usize;
        let key = format!("id{n}");
        let s = match (n >> 5) % 6 {
            0 => "",
            1 => "\0",
            2 => "a\r\n",
            3 => "β / 💧",
            4 => "1",
            _ => key.as_str(),
        };
        let value = match n % 7 {
            0 => json!(null),
            1 => json!({"a":[]}),
            2 => json!(42),
            3 => json!([s]),
            _ => json!(s),
        };
        let range = match (n >> 8) % 10 {
            0 => json!([s]),
            1 => json!([s, value]),
            2 => json!({"bounds":s,"step":value}),
            3 => json!({}),
            4 => json!(null),
            5 => json!(false),
            6 => json!([]),
            7 => json!([s, s, s]),
            8 => json!({"bounds":s,"other":[s]}),
            _ => json!({"bounds":value}),
        };
        let input = match i % 25 {
            0 => json!({"set_style":{"test_id":key,"property":s,"value":value}}),
            1 => json!({"set_token":{"name":key,"value":s,"range":range}}),
            2 => json!({"set_token":[s,key,range]}),
            3 => json!({"set_style":[key,s,value]}),
            4 => json!({"set_token":{"name":value,"value":s,"unknown":range}}),
            5 => json!({"set_token":[s,key]}),
            6 => json!({"set_style":{"property":s,"value":value}}),
            7 => json!({"set_style":{"test_id":s,"property":key}}),
            8 => json!({"set_token":{"name":s,"value":value,"name_extra":s}}),
            9 => json!({"set_token":{"name":s,"value":key},"more":null}),
            10 => json!({"set_style":[s,s]}),
            11 => json!({"set_token":[s]}),
            12 => json!({"set_token":[s,s,range,value]}),
            13 => json!({"set_style":{"test_id":s,"property":value,"value":key}}),
            14 => json!({"set_token":{"not_name":key,"value":s}}),
            15 => json!({"set_token":{"name":key,"value":s,"range":{"bounds":s,"step":null}}}),
            16 => json!({"set_style":{"test_id":key,"property":s,"value":null,"range":range}}),
            17 => json!({"set_token":value}),
            18 => json!({"set_style_extra":[s,s,s]}),
            19 => json!({"set_style":{"test_id":value,"property":key,"value":s}}),
            20 => json!({"set_token":{"name":key,"range":value}}),
            21 => json!({"set_token":{"name":s,"value":key,"range": [value,null]}}),
            22 => {
                json!({"set_style":{"test_id":s,"property":s,"value":value,"unknown":{"ignored":s}}})
            }
            23 => json!({"set_token":{"name":s,"value":s,"range":{"step":s}}}),
            _ => value,
        };
        let expected = serde_json::from_value::<Record>(input.clone())
            .ok()
            .filter(|v| matches!(v, Record::SetStyle { .. } | Record::SetToken { .. }));
        assert_eq!(decode_record(&input), expected, "{i} {input:?}");
        match expected {
            Some(Record::SetStyle { .. }) => style += 1,
            Some(Record::SetToken { .. }) => token += 1,
            _ => refused += 1,
        }
    }
    (style, token, refused)
}

pub fn roles() -> Vec<u8> {
    let mut expected = vec![];
    for r in &contract_lower::forma_vocab().roles {
        expected.push(r.system as u8);
        expected.extend((r.name.len() as u32).to_le_bytes());
        expected.extend(r.name.as_bytes());
    }
    let mut bytes = vec![0; expected.len()];
    let length = k::ses_jobs_roles(&mut bytes).unwrap();
    assert_eq!(length, expected.len() as i64);
    assert_eq!(bytes, expected);
    assert_eq!(
        k::ses_jobs_roles(&mut bytes[..expected.len() - 1]).unwrap(),
        -1
    );
    expected
}

pub fn manifests(iterations: usize) -> (usize, usize) {
    let mut seed = 0x70b5u64;
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    let (mut found, mut missing) = (0, 0);
    for i in 0..iterations {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let n = seed >> 32;
        let key = if n & 1 == 0 { "forma" } else { "fo\\u0072ma" };
        let exists = n & 2 != 0;
        let path = format!(r#""d/{}-\uD83D\uDE03-β.forma""#, n);
        let field = format!(r#""{key}" : {path}"#);
        let mut bytes = match i % 25 {
            0 => format!(r#"{{{field}}}"#),
            1 => format!(r#"{{{field},"forma":"later"}}"#),
            2 => format!(r#"{{{field},"forma":null}}"#),
            3 => format!(r#"{{"else":{{{field}}}}}"#),
            4 => format!(r#"{{{field},"other":[11,{{"a":[]}},false]}}"#),
            5 => format!(r#"{{{field}}}!"#),
            6 => format!(r#"{{"forma":0.4e-2,{field}}}"#),
            7 => format!(r#"{{"forma":[],{field}}}"#),
            8 => format!(r#"{{{field},"forma":{{{field}}}}}"#),
            9 => r#"{"forma":""}"#.to_string(),
            10 => r#"{"forma":"\u0000"}"#.to_string(),
            11 => format!(r#"{{"formaa":"x","nested":[{{{field}}}]}}"#),
            12 => format!(r#"{{{field},"a":1e9999}}"#),
            13 => format!(r#"{{{field},"a":"\uD800"}}"#),
            14 => format!(r#"{{{field},"a":"-"}}"#),
            15 => format!(r#"[{{{field}}}]"#),
            16 => format!(r#"{{"forma":"\t\n\r\b\f\"\\{n}"}}"#),
            17 => format!(r#"{{{field},}}"#),
            18 => format!(r#"{{{field},"foo":{{"forma":"nested"}}}}"#),
            19 => format!(r#"{{"ignore":true,{field},"ignore":null}}"#),
            20 => {
                let depth = 125 + (n % 5) as usize;
                format!(
                    r#"{{{field},"d":{}0{}}}"#,
                    "[".repeat(depth),
                    "]".repeat(depth)
                )
            }
            21 => format!("{{\r\n\t{field}\n}}"),
            22 => format!(r#"{{"forma":"{}"}}"#, "x".repeat(n as usize % 160)),
            23 => r#"   "abc""#.to_string(),
            _ => String::new(),
        }
        .into_bytes();
        if i % 25 == 14 {
            let p = bytes.len() - 3;
            bytes[p] = (i / 25) as u8;
        }
        let obj = std::str::from_utf8(&bytes)
            .ok()
            .and_then(|s| serde_json::from_str::<serde_json::Value>(s).ok());
        let expected = obj
            .as_ref()
            .and_then(|v| v.get("forma")?.as_str())
            .or_else(|| exists.then_some("app.forma"));
        let mut buf = [0; 512];
        let size = k::ses_jobs_manifest(&bytes, exists, &mut buf).unwrap();
        assert!(size >= -1, "{i} {bytes:?}");
        let got = (size >= 0).then(|| std::str::from_utf8(&buf[..size as usize]).unwrap());
        assert_eq!(got, expected, "{i} {bytes:?}");
        if i < 48 {
            std::fs::write(root.join("app.json"), &bytes).unwrap();
            let sibling = root.join("app.forma");
            if exists {
                std::fs::write(&sibling, []).unwrap()
            } else if sibling.exists() {
                std::fs::remove_file(&sibling).unwrap()
            }
            assert_eq!(
                got.map(|s| root.join(s)),
                contract::design_path(&root.join("app.contract")),
                "{i} {bytes:?}"
            );
        }
        if got.is_some() {
            found += 1
        } else {
            missing += 1
        }
    }
    (found, missing)
}
