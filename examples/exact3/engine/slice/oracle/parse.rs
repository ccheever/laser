use crate::bytes;
use toml::Value;
fn size(b: &mut Vec<u8>, text: &str) {
    b.extend((u32::try_from(text.len()).expect("K length exceeds u32")).to_le_bytes());
    b.extend(text.as_bytes());
}
fn write(b: &mut Vec<u8>, value: &Value) {
    match value {
        Value::String(s) => {
            b.push(6);
            size(b, s)
        }
        Value::Float(x) => {
            b.push(9);
            b.extend((*x as f32).to_bits().to_le_bytes());
        }
        Value::Integer(x) => {
            b.push(8);
            size(b, &x.to_string())
        }
        Value::Boolean(x) => b.extend([7, if *x { b't' } else { b'f' }]),
        Value::Array(v) => {
            b.push(2);
            for x in v {
                write(b, x)
            }
            b.push(4)
        }
        Value::Table(t) => {
            b.push(3);
            for (k, x) in t {
                b.push(5);
                size(b, k);
                write(b, x)
            }
            b.push(4)
        }
        _ => unreachable!(),
    }
}
pub fn cases() {
    let fields = [
        "name",
        "construction",
        "awaits_engine",
        "holds",
        "awaits",
        "fails",
        "open",
        "events",
        "reply",
        "inspect",
        "set_token",
        "verdict",
        "url",
        "work",
        "cancelled",
        "shows",
        "writes",
        "reads",
        "site",
        "diff",
        "restored",
        "revision",
        "posted",
        "resize",
        "acknowledge",
        "refuse",
        "whole",
        "withhold",
        "shown",
        "root_width",
    ];
    let notes = include_str!(concat!(env!("RUST_TREE"), "/apps/notes/slice.toml"));
    let parsed: Value = toml::from_str(notes).unwrap();
    let mut count = 0;
    for step in parsed["step"].as_array().unwrap() {
        for (key, x) in step.as_table().unwrap() {
            let id = fields.iter().position(|v| v == key).unwrap() as u8;
            let mut expected = vec![1, id + 17];
            write(&mut expected, x);
            // Canonicalize inline table order without changing field values.
            let text = format!("[[step]]\n{key} = {x}\n");
            let roundtrip: Value = toml::from_str(&text).unwrap();
            assert_eq!(&roundtrip["step"][0][key], x);
            println!(
                "pub fn test_slice_parse_{count}() -> bool:\n\tfacets no_gc, fuel\n\treturn slice_parse_case(text: {}, expected: {})",
                bytes(text.as_bytes()),
                bytes(&expected)
            );
            count += 1;
        }
    }
    for (i, text) in [
        "[[step]]\nname = 'x'\nname = 'b'",
        "[[step]]\nevents = [{text = ['id', 'x']}",
        "[[step]]\nname = \"x",
        "[[step]]\nholds false",
    ]
    .iter()
    .enumerate()
    {
        assert!(toml::from_str::<Value>(text).is_err());
        println!(
            "pub fn test_slice_bad_{i}() -> bool:\n\tfacets no_gc, fuel\n\tvar dst: FixedArray[u8, 256]=fixed_new()\n\treturn slice_parse(src: {}, edit dst: dst.as_mut_slice())==-2",
            bytes(text.as_bytes())
        );
    }
}
pub fn extensions() {
    for (i, (field, assignment)) in [
        (1, r#""name" = "a\u0301\U0001f9f0""#),
        (1, "'name' = \"\"\"\r\na\\\n  b\r\nc\"\"\""),
        (29, "shown = 0x1_f"),
        (29, "shown = 0o77"),
        (29, "shown = 0b1001"),
        (29, "shown = +1_000"),
        (16, r#"shows = {"é tag" = ["é"]}"#),
    ]
    .into_iter()
    .enumerate()
    {
        let text = format!("[[step]]\n{assignment}\n");
        let parsed: Value = toml::from_str(&text).unwrap();
        let mut expected = vec![1, 16 + field];
        write(
            &mut expected,
            parsed["step"][0]
                .as_table()
                .unwrap()
                .values()
                .next()
                .unwrap(),
        );
        println!(
            "pub fn test_slice_extension_{i}() -> bool:\n\tfacets no_gc, fuel\n\treturn slice_parse_case(text: {}, expected: {})",
            bytes(text.as_bytes()),
            bytes(&expected)
        );
    }
    for (i, bad) in [
        r#"name="\ud800""#,
        r#"name="\U00110000""#,
        r#"name="\u303z""#,
        "shown=0b102",
        "shown=0o8",
        "shown=0x8000000000000000",
        "shown=3__4",
    ]
    .into_iter()
    .enumerate()
    {
        let text = format!("[[step]]\n{bad}");
        assert!(toml::from_str::<Value>(&text).is_err());
        println!(
            "pub fn test_slice_extension_bad_{i}() -> bool:\n\tfacets no_gc, fuel\n\tvar dst: FixedArray[u8, 64]=fixed_new()\n\treturn slice_parse(src: {}, edit dst: dst.as_mut_slice())==-2",
            bytes(text.as_bytes())
        );
    }
}
