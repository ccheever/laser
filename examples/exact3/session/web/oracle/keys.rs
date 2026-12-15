#[allow(dead_code)]
#[path = "build.rs"]
mod build;
extern crate exact_session_web;
use serde_json::{json, Value};

include!("changes.rs");
fn main() {
    if std::env::args().nth(1).as_deref() == Some("--roles") {
        let mut bytes = Vec::new();
        let vocab = contract_lower::forma_vocab();
        for role in &vocab.roles {
            bytes.push(role.system as u8);
            bytes.extend(u32::try_from(role.name.len()).unwrap().to_le_bytes());
            bytes.extend(role.name.as_bytes());
        }
        println!("{}",json!([vocab.roles.len(),bytes]));
        return;
    }
    changes();
    reply_vectors();
    let mut values = vec![Value::Null, json!({}), json!(123), json!("")];
    for n in [63, 64, 65] {
        for c in ["a", "b", "A", "0", "9", "f", "F"] {
            values.push(json!(c.repeat(n)));
        }
    }
    for byte in b"/09:@AFG`afg" {
        values.push(json!(format!("{}{}", "1".repeat(63), *byte as char)));
    }
    let mut seed = 12345u32;
    for _ in 0..16 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let mut bytes = vec![b'a'; 64];
        bytes[(seed & 63) as usize] = ((seed >> 7) % 94 + 33) as u8;
        values.push(json!(String::from_utf8(bytes).unwrap()));
    }
    for value in values {
        println!("{}", json!([value, build::key(&value)]));
    }
}

fn reply_vectors() {
    for text in [
        r#"{}"#,
        r#"{"recoverEdit":true,"recoveryPending":true,"editAcknowledged":true,"editDeferred":true,"editAbsent":true,"replayReady":true,"replaySettled":true,"staleSelection":true,"missingInput":true,"inputRefusal":"","error":"late","typeCapture":{"secure":true,"accepted":false}}"#,
        r#"{"recoverEdit":false,"recoveryPending":null,"editAcknowledged":"yes","error":true,"inputRefusal":[],"typeCapture":{"secure":false,"accepted":true}}"#,
        r#"{"typeCapture":{"accepted":true,"secure":false},"typeCapture":{"secure":1}}"#,
        r#"{"typeCapture":{"accepted":true},"typeCapture":null,"accepted":true}"#,
        r#"{"typeCapture":true,"error":"late","error":false}"#,
        r#"{"t\u0079peCapture":{"secur\u0065":true,"\u0061ccepted":true},"recover\u0045dit":true}"#,
        r#"{"typeCapture":{"nested":{"accepted":true},"secure":false},"x":{"accepted":true,"error":"x","missingInput":true}}"#,
        r#"{"typeCapture":[{"secure":true}],"recoveryPendingX":true,"editAcknowledgedX":true,"":false}"#,
        r#"[{"typeCapture":{},"recoverEdit":true}]"#,
        r#"{"typeCapture":{"accepted":null,"secure":false,"secure":null},"inputRefusal":null}"#,
        r#"{"typeCapture":{"accepted":false,"secure":42},"secure":true,"accepted":true}"#,
        r#"{"replayReady":true,"replayReady":false,"error":""}"#,
        "null", "{", "[]?", "true false",
    ] {
        let v=serde_json::from_str::<Value>(text).ok();
        let expected=v.map(|r| {
            let mut words=vec![0u32];
            for key in ["recoverEdit","recoveryPending","editAcknowledged","editDeferred","editAbsent","replayReady","replaySettled","staleSelection","missingInput"] {
                words.push((r[key]==true) as u32);
            }
            for key in ["inputRefusal","error"] {words.push(r[key].is_string() as u32);}
            words.push(r.get("typeCapture").is_some() as u32);
            for key in ["secure","accepted"] {words.push(r["typeCapture"][key].as_bool().map_or(0,|v|1+v as u32));}
            words
        });
        println!("{}",json!(["fields",text,expected]));
    }
    for (prev,bytes) in [(0,""),(1,""),(0,"\n"),(1,"abc\nnext"),(0,"abc"),(16777214,"a\n"),(16777215,"a\n"),(16777216,"x"),(16777217,"")] {
        let mut cursor=std::io::Cursor::new(bytes);
        let mut line=vec![0;prev];
        let result=exact_session_host::read_reply(&mut cursor,&mut line).map_err(|e|e.to_string());
        println!("{}",json!(["chunk",prev,bytes,cursor.position(),result]));
    }
}
