use exact_style_api::*;
use serde_json::{json, Value};
fn rust(root: u32, s: &str) -> Option<String> {
    macro_rules! read {
        ($t:ty) => {
            serde_json::from_str::<$t>(s)
                .ok()
                .map(|x| serde_json::to_string(&x).unwrap())
        };
    }
    match root {
        0 => read!(StyleTrace),
        1 => read!(StyleValue),
        2 => read!(StyleOrigin),
        3 => read!(DefaultOwner),
        4 => read!(StyleRange),
        5 => read!(SelectedDeclaration),
        6 => read!(SelectionInput),
        7 => read!(OmittedReader),
        _ => unreachable!(),
    }
}
fn row(x: u32) -> Value {
    let r = json!({"file":"src/é\t😀","start":x,"end":4294967295u32,"line":0,"col":1,"end_line":2,"end_col":3});
    let owner = json!({"kind":"default","owner":"css"});
    let origin = match x % 7 {
        0 => json!({"kind":"authored","range":r}),
        1 => json!({"kind":"shared","applying":r,"declaration":r}),
        2 => {
            json!({"kind":"token","name":"a","binding":{"kind":"token","name":"b","binding":owner,"links":[]},"links":[r,r]})
        }
        3 => {
            json!({"kind":"omitted","record":{"token":"a","applying":r,"alias":r,"dial":"b","declaration":r,"kind":"d","value":"e"},"default":owner})
        }
        4 => json!({"kind":"component_default","range":r}),
        5 => json!({"kind":"inherited","node":x,"property":"font"}),
        _ => json!({"kind":"default","owner":"platform"}),
    };
    let mut v =
        json!({"node":x,"property":"width","value":"a\"b\\c\n","origin":origin,"extra":true});
    if x % 3 == 0 {
        v["selection"] = json!({"candidates":[r],"winner":x,"inputs":[{"kind":"condition","value":true,"reads":["a","b"]},{"kind":"state","name":"x","value":false,"reads":[]},{"kind":"mode","axis":"dark","value":"on"}]})
    } else if x % 3 == 1 {
        v["selection"] = Value::Null
    }
    v
}
fn cases(mut emit: impl FnMut(u32, String)) {
    for x in 0..7 {
        emit(0, json!([row(x), row(6)]).to_string())
    }
    emit(1, row(u32::MAX).to_string());
    for (k, s) in [
        (0, "[]"),
        (0, "{}"),
        (0, "["),
        (0, "[true,]"),
        (1, "{}"),
        (2, r#"{"kind":"default","owner":"js"}"#),
        (2, r#"{"owner":"css","kind":"default","extra":[]}"#),
        (3, r#""\u0063ss""#),
        (3, r#""platform""#),
        (
            4,
            r#"{"file":"\ud83d\ude00","start":1,"end":0,"line":0,"col":0,"end_line":0,"end_col":0}"#,
        ),
        (4, r#"["f",1,2,3,4,5,6]"#),
        (5, r#"{"inputs":[],"candidates":[]}"#),
        (6, r#"{"kind":"state","value":1}"#),
        (6, r#"{"kind":"mode","axis":"a","value":"b","axis":"c"}"#),
        (3, r#""\ud800""#),
        (3, r#""\x00""#),
        (5, r#"{"inputs":[],"candidates":[],"winner":-1}"#),
    ] {
        emit(k, s.into());
    }
    let range = json!(["f", 1, 2, 3, 4, 5, 6]);
    let origin = json!({"kind":"default","owner":"css"});
    for (k, v) in [
        (2, json!(["default", "css"])),
        (2, json!(["authored", range])),
        (6, json!(["mode", "a", "b"])),
        (6, json!(["condition", true, []])),
        (3, json!({"css":null})),
        (3, json!({"platform":null})),
        (2, json!({"kind":"default","owner":{"css":null}})),
        (1, json!([0, "w", "v", origin])),
        (0, json!([[0, "w", "v", origin]])),
        (6, json!(["condition", null, []])),
        (4, json!([null, 1, 2, 3, 4, 5, 6])),
        (3, json!({"css":1})),
        (3, json!({"css":null,"x":0})),
    ] {
        emit(k, v.to_string())
    }
    let fields = r#""file":"f","start":1,"end":2,"line":3,"col":4,"end_line":5,"end_col":6"#;
    for depth in [126, 127, 128, 129] {
        let x = format!("{}0{}", "[".repeat(depth), "]".repeat(depth));
        emit(4, format!(r#"{{"x":{x},{fields}}}"#));
        emit(2, format!(r#"{{"kind":"default","owner":"css","x":{x}}}"#));
    }
    for x in [
        r#"\ud800"#,
        r#"\udc00"#,
        r#"\ud83dx"#,
        r#"\udbff"#,
        r#"\ud800\uE000"#,
        r#"\ud800\nDC00"#,
        r#"\u006g"#,
        "\x1f",
    ] {
        emit(4, format!(r#"{{"x":"{x}",{fields}}}"#));
        emit(4, format!(r#"["{x}",1,2,3,4,5,6]"#));
    }
    for x in [
        "1e999",
        "-1e999",
        "1.8e308",
        "1.7976931348623157e308",
        "0e999",
        "01",
        "1e1",
        "1.0",
        "-0",
        "0.1",
    ] {
        emit(2, format!(r#"{{"kind":"default","owner":"css","x":{x}}}"#));
        emit(4, format!(r#"["f",{x},2,3,4,5,6]"#));
    }
    for s in [
        r#"["\ud800\udc00",1,2,3,4,5,6]"#,
        r#"["\uffff\b\f\r",1,2,3,4,5,6]"#,
        r#"["\ud800\uE000",1,2,3,4,5,6]"#,
        r#"["\ud800\nDC00",1,2,3,4,5,6]"#,
        r#" ["f", 1,2,3,4,5,6] "#,
        r#"[null,1,2,3,4,5,6]"#,
    ] {
        emit(4, s.into());
    }
    for val in ["1e+3", "1e-3", "1e", "1e+", "1e-", "[1,]", "{1:0}", "[0]"] {
        emit(4, format!(r#"{{"extra":{val},{fields}}}"#));
    }
    for depth in [125, 126, 127] {
        let prefix = r#"["token","t","#.repeat(depth);
        let suffix = ",[]]".repeat(depth);
        emit(2, format!(r#"{prefix}["default","css"]{suffix}"#));
    }
    for depth in [123, 124, 125, 126, 127] {
        for (open, close) in [("[", "]"), (r#"{"x":"#, "}")] {
            let extra = format!("{}0{}", open.repeat(depth), close.repeat(depth));
            emit(
                0,
                format!(r#"[[0,"w","v",{{"kind":"default","owner":"css","extra":{extra}}}]]"#),
            );
        }
    }
    let mut omitted = row(3)["origin"]["record"].clone();
    emit(7, omitted.to_string());
    omitted["unknown"] = json!(1);
    emit(7, omitted.to_string());
    let mut seed = 729u32;
    for _ in 0..10 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let mut v = row(seed);
        emit(1, v.to_string());
        v["node"] = json!(4294967296u64);
        emit(1, v.to_string());
    }
}
fn literal(s: &str) -> String {
    format!(
        "b\"{}\"",
        s.bytes().map(|b| format!("\\x{b:02x}")).collect::<String>()
    )
}
fn main() {
    // Pass the original escapes to the vendored reader before normalization.
    println!("pub fn test_style_surrogate_bounds() -> bool:");
    for low in [0xdbffu16, 0xdc00, 0xdfff, 0xe000] {
        let raw = format!(r#""\ud83d\u{low:04x}""#);
        let decoded = serde_json::from_str::<String>(&raw);
        println!(
            "\tif not style_escape_vector(s: {}, ok: {}, expected: {}): return false",
            literal(&raw),
            decoded.is_ok(),
            literal(&decoded.unwrap_or_default())
        );
    }
    println!("\treturn true");
    println!("pub fn test_style_vectors() -> bool:");
    cases(|k, s| {
        let r = rust(k, &s);
        println!(
            "\tif not style_vector(root: {k}, s: {}, ok: {}, expected: {}): return false",
            literal(&s),
            r.is_some(),
            literal(&r.unwrap_or_default())
        );
    });
    println!("\treturn true");
}
