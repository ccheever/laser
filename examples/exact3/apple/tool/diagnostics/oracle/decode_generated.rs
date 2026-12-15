// Mutate both the written JSON grammar and typed values. Keep the bytes
// from before Value parsing, including invalid UTF-8 and duplicate keys.
fn decode_generated() -> usize {
    let mut seed = 0x26ce_d105u32;
    let mut next = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        seed as usize
    };
    let mut raw = Vec::new();
    let mut tape = vec![0; 4 * 8193];
    let mut doc = vec![0; 8192];
    let mut b = vec![0; 8192];
    let mut error = vec![0; 16384];
    let mut count = 0;
    let values = [
        "null",
        "false",
        "true",
        r#""hello\n""#,
        r#""a\u0000""#,
        "-0",
        "-1",
        "42",
        "1e300",
        "18446744073709551615",
        "18446744073709551616",
        "[]",
        "{}",
        "[{}]",
        r#""warning""#,
        r#""internal""#,
        r#""finding""#,
        r#"{"usage":null}"#,
        r#"["x"]"#,
        r#""error""#,
    ];
    let fields = [
        "class",
        "severity",
        "id",
        "message",
        "range",
        "doc",
        "related",
        "consequences",
        "fixes",
        "host_fact",
        "lost",
        "expected",
        "actual",
        "other",
    ];
    for i in 0..1_000_000 {
        raw.clear();
        let v = values[next() % values.len()];
        let key = fields[next() % fields.len()];
        let word = next();
        match i%7 {
            0 => raw.extend(format!(r#"{{"result":{word},"findings":{v}}}"#).bytes()),
            1|2 => raw.extend(format!(r#"{{"findings":[{{"class":"usage","severity":"error","id":"n{word}","message":"x","doc":"d","related":[],"consequences":[],"fixes":[],"{key}":{v}}}]}}"#).bytes()),
            3 => {
                let depth=next()%132;
                raw.extend(format!("{{\"findings\":[],\"result\":{}{}{} }}","[".repeat(depth),word,"]".repeat(depth)).bytes());
            }
            4 => raw.extend(format!(r#"{{"findings":[],"result":["\u{:04x}",{}e{}]}}"#,word&65535,word,next()%400).bytes()),
            5 => raw.extend(format!("{{\n  \"findings\": [{{\"{key}\":{v}}}],\n  \"result\":{word}\n}}").bytes()),
            _ => raw.extend(format!(r#"{{"f\u0069ndings":[{{}}],"findings":[],"result":"n{word}"}}"#).bytes()),
        }
        if i % 7 == 5 || i % 11 == 0 {
            let pos = next() % raw.len();
            raw[pos] = (i % 256) as u8;
            if i % 5 == 0 {
                raw.truncate(next() % (raw.len() + 1));
            }
        }
        let reference = control::reference(&raw);
        let n =
            ffi::at_qualification_decode(&raw, &mut doc, &mut b, &mut tape, &mut error).unwrap();
        let expected = match &reference {
            Ok(bytes) => bytes.as_slice(),
            Err(s) => s.as_bytes(),
        };
        let got = if n > 0 {
            &doc[..n as usize]
        } else {
            &error[..(-n) as usize]
        };
        if (n > 0) != reference.is_ok() || got != expected {
            panic!(
                "case {i} raw {raw:?} expected {:?}, got {n} {:?}",
                String::from_utf8_lossy(expected),
                String::from_utf8_lossy(got)
            );
        }
        count += 1;
    }
    count
}
