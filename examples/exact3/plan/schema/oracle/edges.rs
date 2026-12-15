// Both modules are supplied in the scratch checkout. The first is the
// unmodified digest module, the second the actual Cargo bridge.
#[path = "adapter/digest.rs"]
mod bridge;
mod digest;
include!("pascal.rs");
use schema_rows::schema as k;
use serde_json::{json, Value};

fn main() {
    let mut mismatches = 0;
    let mut scalars = 0;
    for c in (0..=0x10ffff).filter_map(char::from_u32) {
        let mut out = [0; 16];
        let text = c.to_string();
        let expected = pascal(&text);
        let n = k::plan_schema_pascal(text.as_bytes(), &mut out).unwrap();
        if n != expected.len() as i64 || out[..n as usize] != *expected.as_bytes() {
            if mismatches == 0 {
                eprintln!("first pascal difference {c:?}, Rust {expected:?}, K {out:?}");
            }
            mismatches += 1;
        }
        for upper in [false, true] {
            let mut mapped = [0; 3];
            let n = k::base_char_case(c as u32, upper, &mut mapped).unwrap();
            let actual = mapped[..n as usize].iter().copied();
            if upper {
                assert!(actual.eq(c.to_uppercase().map(u32::from)), "upper {c:?}");
            } else {
                assert!(actual.eq(c.to_lowercase().map(u32::from)), "lower {c:?}");
            }
        }
        scalars += 1;
    }
    println!("scalars {scalars} differences {mismatches}");
    let mut depths = 0;
    for d in [0, 1, 123, 124, 125, 126, 127, 128, 129, 256, 512] {
        let mut v = json!(0);
        for _ in 0..d {
            v = Value::Array(vec![v]);
        }
        let table = json!({"name":"x","v":v});
        let ops = json!([]);
        for mode in 0..3 {
            let expected = match mode {
                0 => digest::digest(v.clone()),
                1 => digest::core_abi_digest(json!({"v":v})),
                _ => digest::table_digest(&table, &ops),
            };
            let actual = std::panic::catch_unwind(|| match mode {
                0 => bridge::digest(v.clone()),
                1 => bridge::core_abi_digest(json!({"v":v})),
                _ => bridge::table_digest(&table, &ops),
            });
            if actual.ok() != Some(expected) {
                eprintln!("depth {d}, mode {mode} expected {expected:016x}");
                mismatches += 1;
            }
            depths += 1;
        }
    }
    println!("depths {depths}");
    assert_eq!(mismatches, 0);
}
