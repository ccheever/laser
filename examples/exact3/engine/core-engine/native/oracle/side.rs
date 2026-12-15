#[test]
fn ce_native_side_inputs() {
    use exact_plan::{EventKind, Value};
    use std::io::Write;
    let mut f = std::fs::File::create(std::env::var("CE_SIDE").unwrap()).unwrap();
    for data in [
        "",
        r#"{"exact-gesture":""}"#,
        r#"{"exact-gesture":"tap()"}"#,
        r#"{"exact-gesture":"a\n\r\t\"\\\/\z"}"#,
        r#"{"exact-gesture":"海\🦎"}"#,
        r#"{"exact-gesture":"unterminated"#,
        r#"{"exact-gesture":"\"#,
        r#"{"exact-gesture": "extra space"}"#,
    ] {
        writeln!(
            f,
            "{}",
            serde_json::json!(["gesture", data, gesture_spec(data)])
        )
        .unwrap();
    }
    let mut seed = 191826u32;
    for x in [
        "-0", "0.1", "-1e250", "1e309", "1e-323", "+2.50", "NaN", "-inf", "", " 1", "1.", "0x01",
    ] {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let wire = format!("x-exact/move\n{x}\n{seed}\n-3.25\n0\n海\n");
        for (tag, event) in [EventKind::Dragover, EventKind::Dragleave, EventKind::Drop]
            .into_iter()
            .enumerate()
        {
            let out = local_drop(&Properties::default(), &wire, event).map(|v| {
                let Value::Record(fields) = v else { panic!() };
                [0, 1, 7, 8].map(|i| fields[i].as_number().unwrap().to_bits())
            });
            writeln!(f, "{}", serde_json::json!(["drop", wire, tag, out])).unwrap();
        }
    }
}
