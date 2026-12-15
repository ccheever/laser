use exact_plan::Value;
fn main() {
    let strings = [
        "",
        "\0",
        "a",
        "a\0",
        "a\0b",
        "é",
        "e\u{301}",
        "漢字",
        "👍🏽",
        "12345678901234",
        "12345678901235",
        "123456789012345",
        "123456789012346",
        "ééééééé",
        "éééééééx",
        "bold",
        "bolt",
        "bolder",
        "exactly14bytes",
        "fifteen bytes!!",
        "éééééééé",
        "👍👍👍",
        "👍👍👍👍",
        "yyyyyyyyyyyyyyyyyyyy",
        "xxxxxxxxxxxxxxxxxxxxxxxxxxxxxx",
    ];
    let mut d = vec![];
    for a in strings {
        for b in strings {
            let mut body = vec![];
            for s in [a, b] {
                let v = Value::str(s);
                body.push(u8::try_from(s.len()).unwrap());
                body.extend(s.as_bytes());
                body.push(matches!(v, Value::InlineStr(_)) as u8);
                body.extend(
                    v.str_identity()
                        .filter(|_| matches!(v, Value::InlineStr(_)))
                        .unwrap_or_default()
                        .to_le_bytes(),
                );
            }
            for x in [Value::str(a), Value::str_shared_for_tests(a)] {
                for y in [Value::str(b), Value::str_shared_for_tests(b)] {
                    body.push((x == y) as u8);
                    body.push(Value::same_str(&x, &y) as u8);
                }
            }
            d.extend(u32::try_from(body.len()).unwrap().to_le_bytes());
            d.extend(body);
        }
    }
    std::fs::write("texts.bin", d).unwrap();
}
