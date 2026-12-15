fn main() {
    let mut observations = Vec::new();
    for raw in [
        r#"{"findings":[{}]}"#,
        r#"{"findings":42}"#,
        r#"{"findings":[}"#,
    ] {
        let result = serde_json::from_str::<serde_json::Value>(raw).and_then(|v| {
            serde_json::from_value::<Vec<exact_diag::Diagnostic>>(v["findings"].clone())
        });
        observations.push((raw, result.unwrap_err().to_string()));
    }
    println!("{}", serde_json::to_string(&observations).unwrap());
}
