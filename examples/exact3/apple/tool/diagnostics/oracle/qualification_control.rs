use serde_json::{json, Value};
type Findings = Vec<exact_diag::Diagnostic>;

// Keep the two independent conversions and indexing from qualify() in order.
// Return the canonical input on success, including any ignored outer fields.
pub fn reference(s: &[u8]) -> std::result::Result<Vec<u8>, String> {
    let doc: Value = serde_json::from_slice(s).map_err(|e| e.to_string())?;
    serde_json::from_value::<Findings>(doc["findings"].clone()).map_err(|e| e.to_string())?;
    Ok(serde_json::to_vec(&doc).unwrap())
}

fn record(s: &[u8]) {
    let (ok, text) = match reference(s) {
        Ok(v) => (true, String::from_utf8(v).unwrap()),
        Err(e) => (false, e),
    };
    println!("{}", json!(["decode", s, ok, text]));
}

fn main() {
    for s in [
        r#"{"findings":[{}]}"#,
        r#"{"findings":42}"#,
        r#"{"findings":[}"#,
        "",
        "[",
        "{",
        "\"",
        "true false",
        "[1 2]",
        "{\"k\" 1}",
        "{\"k\":1 2}",
        "null",
        "tue",
        "1.",
        "-1e999",
        "00",
        "{1:2}",
        "[1,]",
        r#""\q""#,
        r#""\u12xz""#,
        r#""\ud800""#,
        r#""\udc00""#,
        r#""\ud800\""#,
        "\"\u{1}\"",
        "\n[\n1,\n",
        "{\n  \"x\": 2,\n  \"findings\": [no]}",
        r#"{"findings":[],"result":[false,null,"\ud834\udd1e",-0,2.30]}"#,
        r#"{"findings":1,"f\u0069ndings":[],"a":true}"#,
        &"[".repeat(128),
    ] {
        record(s.as_bytes());
    }
    record(b"\"\xff\"");
    let valid = json!({"id":"x","class":"finding","severity":"error","message":"oops",
                       "doc":"","fixes":[],"consequences":[],"related":[]});
    let mut rich = valid.clone();
    let location = json!({"file":"a","start":0,"end":u64::MAX,"line":1,"column":1});
    rich["range"] = location.clone();
    rich["expected"] = json!("ok");
    rich["host_fact"] = json!({"host":"mac","fact":"x"});
    rich["related"] = json!([{"range":location,"note":"check"}]);
    rich["fixes"] = json!([{"title":"x","applicability":"none","action":{"kind":"command","argv":["a"]}},
        {"title":"y","applicability":"machine-applicable","action":{"kind":"edit","files":[
            {"file":"a","revision":"b","replacements":[{"start":0,"end":5,"text":"hello"}]}]}}]);
    rich["consequences"] = json!([valid]);
    for doc in [
        json!([]),
        json!([valid]),
        json!([rich]),
        json!([[
            "x",
            "finding",
            "error",
            "ok",
            null,
            null,
            null,
            null,
            [],
            null,
            [],
            "",
            []
        ]]),
    ] {
        record(&serde_json::to_vec(&json!({"findings":doc})).unwrap());
    }
    for v in [
        json!(null),
        json!(false),
        json!(-1),
        json!(0),
        json!(1.5),
        json!("x\n\"🦀"),
        json!({}),
        json!([]),
        json!([1]),
        json!({"other":1}),
    ] {
        for key in [
            "",
            "/0",
            "/0/id",
            "/0/class",
            "/0/severity",
            "/0/expected",
            "/0/consequences",
            "/0/range",
            "/0/range/end",
            "/0/related/0",
            "/0/host_fact",
            "/0/fixes/0",
            "/0/fixes/0/action",
            "/0/fixes/0/action/kind",
            "/0/fixes/0/action/argv",
            "/0/fixes/0/applicability",
            "/0/fixes/1/action/files/0",
            "/0/fixes/1/action/files/0/replacements/0",
        ] {
            let mut list = json!([rich]);
            *list.pointer_mut(key).unwrap() = v.clone();
            record(&serde_json::to_vec(&json!({"findings":list})).unwrap());
        }
    }
    for v in [
        json!({"finding":null}),
        json!({"finding":1}),
        json!({"finding":0,"usage":0}),
        json!({"usage":true}),
        json!({"warning":null}),
        json!({"none":[]}),
        json!({"error":[1]}),
        json!({"kind":"command"}),
        json!({"kind":"command","files":[]}),
        json!({"kind":"edit","argv":[]}),
        json!({"kind":"edit","files":[],"x":1}),
        json!(["command", ["hi"]]),
        json!(["command"]),
        json!(["edit"]),
        json!(["edit", [], 5]),
        json!([1, 2, 3, 4]),
        json!([
            "x",
            "usage",
            "error",
            "x",
            null,
            null,
            null,
            null,
            [],
            null,
            [],
            "",
            [],
            0
        ]),
        json!({"id":1,"bad\n\"key":2}),
        json!("a\u{0000}\u{0001}"),
        json!(-0.0),
        json!(1e30),
    ] {
        for key in [
            "/0",
            "/0/class",
            "/0/severity",
            "/0/fixes/0/applicability",
            "/0/fixes/0/action",
            "/0/range/end",
            "/0/range",
            "/0/host_fact",
        ] {
            let mut list = json!([rich]);
            *list.pointer_mut(key).unwrap() = v.clone();
            record(&serde_json::to_vec(&json!({"findings":list})).unwrap());
        }
    }
    for key in valid.as_object().unwrap().keys() {
        let mut item = valid.clone();
        item.as_object_mut().unwrap().remove(key);
        record(&serde_json::to_vec(&json!({"findings":[item]})).unwrap());
    }
}
