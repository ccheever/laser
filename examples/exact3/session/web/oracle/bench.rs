#[allow(dead_code)]
mod build;
#[allow(unused)]
mod k {
    include!("sw.rs");
}
use serde_json::{json, Value};
use std::{hint::black_box, time::Instant};

fn receipt(v: &Value) -> Result<String, String> {
    let mut dst = [0; 96];
    let n = k::sw_receipt(v.as_str().unwrap_or_default().as_bytes(), &mut dst).unwrap();
    assert_ne!(n, 0);
    let text = String::from_utf8(dst[..n.unsigned_abs() as usize].to_vec()).unwrap();
    if n > 0 {
        Ok(text)
    } else {
        Err(text)
    }
}
fn sample(f: fn(&Value) -> Result<String, String>, values: &[Value]) -> u128 {
    let start = Instant::now();
    for _ in 0..25000 {
        for v in values {
            let _ = black_box(f(black_box(v)));
        }
    }
    start.elapsed().as_nanos()
}
fn main() {
    let values = [
        json!("a".repeat(64)),
        json!("AF02".repeat(16)),
        json!("x".repeat(64)),
        Value::Null,
    ];
    for v in &values {
        assert_eq!(build::key(v), receipt(v));
    }
    let capacity = |f: fn(&Value) -> Result<String,String>| {
        values.iter().map(|v| f(v).unwrap_or_else(|s| s).capacity()).collect::<Vec<_>>()
    };
    println!("{}", json!([capacity(build::key), capacity(receipt)]));
    for i in 0..11 {
        let pair = if i % 2 == 0 {
            [sample(build::key, &values), sample(receipt, &values)]
        } else {
            let k = sample(receipt, &values);
            [sample(build::key, &values), k]
        };
        println!("{}", json!(pair));
    }
}
