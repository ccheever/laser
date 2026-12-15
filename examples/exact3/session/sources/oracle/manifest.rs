pub fn expected(text: &[u8]) -> Option<String> {
    serde_json::from_slice::<serde_json::Value>(text)
        .ok()?
        .get("name")?
        .as_str()
        .map(str::to_owned)
}

pub fn cases() -> Vec<&'static [u8]> {
    vec![
        b"",
        b"[",
        br#""standalone""#,
        b"{}",
        br#"{"name":"@app/core"}"#,
        br#"{"name":""}"#,
        br#"{"name":"x","name":"y"}"#,
        br#"{"name":"x","name":null}"#,
        br#"{"name":3,"n\u0061me":"escaped\u0020\ud801\udc37"}"#,
        br#"{"name":"x","child":{"name":"bad"}}"#,
        br#"[{"name":"x"}]"#,
        br#"{"name":["x"]}"#,
        br#"{"name":{"name":"x"}}"#,
        br#"{"name":"x","extra":1e9999}"#,
        br#"{"name":"x"} false"#,
        b"{\"name\":\"\xff\"}",
        br#"{"name":"\ud800"}"#,
        br#"null"#,
        br#"{"name":"x","extra":[true,null,0.01e+8]}"#,
    ]
}
