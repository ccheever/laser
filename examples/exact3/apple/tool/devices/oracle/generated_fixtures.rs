// The two helpers below are lifted verbatim from the pinned Rust tests.
use serde_json::{Value, json};
use std::collections::BTreeSet;
type Check = Result<(), String>;
fn check(ok: bool, message: &str) -> Check {
    if ok { Ok(()) } else { Err(message.into()) }
}
include!("fixture_helpers.inc");

fn compare(row: Value, press: bool, out: &mut [u8]) {
    let expected = if press {
        shown_presses(&row).err().unwrap_or_default()
    } else {
        let cases = row["cases"].as_array().unwrap();
        let rows = row["rows"].as_array().unwrap();
        let awaited = row["awaited"].as_array().unwrap();
        qualify_with(cases, rows, awaited)
            .into_iter()
            .map(|e| format!("{e}\n"))
            .collect()
    };
    let input = row.to_string();
    let n = super::k::at_devices_fixture(input.as_bytes(), press, out)
        .unwrap_or_else(|e| panic!("{input}: {e:?}")) as usize;
    assert_eq!(
        out.get(..n),
        Some(expected.as_bytes()),
        "{input}: expected {expected:?}, got {:?}",
        String::from_utf8_lossy(&out[..n.min(out.len())])
    );
}

pub fn run(x: u32, out: &mut [u8]) {
    let mut press = json!({"node":x,"generation":3,"revision":9});
    let mut shown = json!({"generation":3,"revision":9,"input":{"Press":{"node":x}}});
    match x % 16 {
        0 => press["extra"] = json!(x),
        1 => {
            shown["input"]["Press"] = json!({});
            press["node"] = Value::Null;
        }
        2 => {
            press.as_object_mut().unwrap().remove("node");
            shown["input"]["Press"] = json!({});
        }
        3 => {
            shown.as_object_mut().unwrap().remove("revision");
            press["revision"] = Value::Null;
        }
        4 => shown["generation"] = json!(0),
        5 => shown["generation"] = json!(-1),
        6 => shown["generation"] = json!(3.0),
        7 => {
            press["generation"] = json!(u64::MAX);
            shown["generation"] = json!(u64::MAX);
        }
        8 => {
            press["node"] = json!([x,{"v":-0.0}]);
            shown["input"]["Press"]["node"] = json!([x,{"v":0.0}]);
        }
        9 => shown["input"] = Value::Null,
        10 => press["node"] = json!(f64::from(x)),
        11 => press = json!(x),
        12 => shown["revision"] = json!(x),
        13 => press["generation"] = json!(1),
        14 => {
            press["node"] = json!(false);
            shown["hint"] = json!(x);
            shown["input"]["Press"]["node"] = json!(false);
        }
        _ => {}
    }
    let mut row = json!({"turns":[{"cause":{"Event":{"Shown":shown}}}],"presses":[press]});
    match (x >> 8) % 9 {
        0 => row["turns"] = Value::Null,
        1 => row["presses"] = json!(false),
        2 => row["turns"][0]["cause"]["Event"]["Press"] = Value::Null,
        3 => row["turns"] = json!([row["turns"][0], row["turns"][0]]),
        4 => row["presses"] = json!([press, press]),
        _ => {}
    }
    compare(row, true, out);

    let name = format!("{}{}", ["", "a\n", "🧭", "0x", "b\0"][x as usize % 5], x);
    let other = if x & 32 == 0 { "z" } else { "" };
    let mut cases = vec![json!({"name":other}), json!({"name":name})];
    if x & 64 != 0 {
        cases.push(cases[0].clone());
    }
    let mut err = json!({"step":x,"observation":[x,null],"diagnostic":format!("line 0x{x:08x}!0x0x{0:X}?",x)});
    let mut expected =
        json!({"case":name,"step":x,"observation":[x,null],"diagnostic":"line 0xAB!0x0xD?"});
    match (x >> 7) % 9 {
        0 => err["diagnostic"] = json!("wrong"),
        1 => err["diagnostic"] = Value::Null,
        2 => {
            err.as_object_mut().unwrap().remove("step");
            expected["step"] = Value::Null;
        }
        3 => err["observation"] = json!({"x":x}),
        4 => {
            err["diagnostic"] = json!("0x");
            expected["diagnostic"] = json!("0xFF");
        }
        5 => {
            err["diagnostic"] = json!("0x0xFx");
            expected["diagnostic"] = json!("0x10xax");
        }
        6 => expected["case"] = json!(other),
        _ => {}
    }
    let mut result = json!({"name":name,"failures":[err]});
    match (x >> 12) % 8 {
        0 => result["name"] = Value::Null,
        1 => result["failures"] = json!({}),
        2 => result["failures"] = json!([]),
        3 => result["failures"] = json!([err, err]),
        4 => result["name"] = json!("other"),
        _ => {}
    }
    let mut rows = vec![result];
    if x & 2 != 0 {
        rows.push(rows[0].clone());
    }
    if x & 4 != 0 {
        rows.push(json!({"name":other,"failures":[]}));
    }
    let mut awaited = vec![expected];
    if x & 8 != 0 {
        awaited.push(awaited[0].clone());
    }
    compare(
        json!({"cases":cases,"rows":rows,"awaited":awaited}),
        false,
        out,
    );
}
