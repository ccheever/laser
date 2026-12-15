#[allow(dead_code)]
#[path = "build.rs"]
mod build;
extern crate exact_session_web;
use serde_json::{json, Value};

include!("changes.rs");
fn main() {
    changes();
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
