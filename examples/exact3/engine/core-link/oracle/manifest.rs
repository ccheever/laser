use super::{link, projection::value_rows};
use std::path::Path;
pub fn cases() {
    let path = Path::new("manifest-case.json");
    let mut plan=contract::compile("component App:\n  action copy:\n    copyText(\"hi\")\n  view:\n    button \"Copy\" press=copy\n").unwrap();
    let quiet = exact_plan::Plan::default();
    let _ = std::fs::remove_file(path);
    for p in [&quiet, &plan] {
        let answer = link::app_clipboard_writer(p, path);
        println!(
            "{}",
            serde_json::json!([
                "manifest",
                exact_core_plan::clipboard_writer_required(p) as u32 * 4096,
                2,
                [],
                answer
            ])
        );
    }
    let mut samples = vec![
        b"".to_vec(),
        b"[\"x\"".to_vec(),
        b"{".to_vec(),
        b"\"".to_vec(),
        b"{\"x\" 42}".to_vec(),
        b"[0 0]".to_vec(),
        b"{\"a\":0 0}".to_vec(),
        b"falsx".to_vec(),
        b"!!".to_vec(),
        b"\"\\z\"".to_vec(),
        b"01".to_vec(),
        b"1e999".to_vec(),
        b"\"\\uDC00\"".to_vec(),
        b"\"\x01\"".to_vec(),
        b"{1:2}".to_vec(),
        b"\"\\ud800x\"".to_vec(),
        b"[0,]".to_vec(),
        b"[]x".to_vec(),
        b"\"\\ud800\\u1234\"".to_vec(),
        vec![91; 128],
        b"\"\xff\"".to_vec(),
        b"\n\n".to_vec(),
        b"{\n  \"foo\":\n}".to_vec(),
    ];
    for s in [
        r#"{"grants":["clipboard.write"]}"#,
        r#"{"grants":["clipboard.write"],"grants":null}"#,
        r#"{"grants":["clipboard.write",false,{},[]]}"#,
        r#"{"gr\u0061nts":["clipboard.\u0077rite"]}"#,
        r#"{"grants":{"nested":["clipboard.write"]}}"#,
        r#"{"grants":["clipboard.read"]}"#,
        r#"{"grants":[[],"clipboard.write"]}"#,
        r#"{"grants":[],"extraX":["clipboard.write"]}"#,
        r#"{"grants":["clipboard.writ\u0065"]}"#,
        r#"[["clipboard.write"]]"#,
        r#"{"xxxxxx":["clipboard.write"]}"#,
        r#"{"grants":[],"other":{"x":true}}"#,
        r#"{"grants":"clipboard.write"}"#,
        "true",
        "null",
    ] {
        samples.push(s.as_bytes().to_vec())
    }
    for bad in [false, true] {
        if bad {
            let row = plan.actions[0].body;
            let bytes = plan.code(row);
            let pos = bytes.iter().rposition(|&b| b == 35).unwrap();
            plan.code.to_mut()[row.offset as usize + pos + 5] = 2;
        }
        let flags = if bad { 12288 } else { 4096 };
        for bytes in &samples {
            std::fs::write(path, bytes).unwrap();
            let answer = link::app_clipboard_writer(&plan, path);
            println!(
                "{}",
                serde_json::json!(["manifest", flags, 1, bytes, answer])
            );
            if let Ok(value) = serde_json::from_slice(bytes) {
                let q = value_rows(&value);
                let result = link::clipboard_writer(&plan, &value);
                println!(
                    "{}",
                    serde_json::json!(["value_grant", flags, q.a, q.text, result])
                );
            }
        }
    }
}
