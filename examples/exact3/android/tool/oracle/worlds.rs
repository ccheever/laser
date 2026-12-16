fn app_case(s: &str, save: bool) {
    let mut dst = vec![0; s.len()];
    let mut offsets = [0; 3];
    let result = serde_json::from_str::<serde_json::Value>(s);
    let status = ffi::at_app_worlds(s.as_bytes(), &mut dst, &mut offsets).unwrap();
    let mut answer="var dst: FixedArray[u8,512]=fixed_new()|var spans: FixedArray[u32,3]=fixed_new()|return at_app_worlds(data: s,edit dst: dst.as_mut_slice(),edit offsets: spans.as_mut_slice())==".to_owned();
    let expected = match result {
        Err(_) => 9,
        Ok(value) => {
            let spec = parse_worlds_value(&value);
            match spec {
                Ok(None) => 0,
                Ok(Some(spec)) => {
                    let [start, stem, end] = offsets.map(|i| i as usize);
                    assert_eq!(&dst[start..end], spec.package.as_bytes(), "{s:?}");
                    assert_eq!(&dst[stem..end], spec.stem.as_bytes(), "{s:?}");
                    answer+=&format!("1 and spans[2]-spans[0]=={} and spans[2]-spans[1]=={} and dst.as_slice().eq_at(spans[0],b{:?}) and dst.as_slice().eq_at(spans[1],b{:?})",spec.package.len(),spec.stem.len(),spec.package,spec.stem);
                    1
                }
                Err(error) => {
                    let prefixes = [
                        "app.json `worlds`",
                        "Android embedded apps",
                        "unsupported Android worlds key",
                        "app.json `worlds.world` must be a package",
                        "app.json `worlds.world` must not",
                        "invalid world package",
                        "world package",
                    ];
                    prefixes.iter().position(|p| error.starts_with(p)).unwrap() as u32 + 2
                }
            }
        }
    };
    assert_eq!(status, expected, "{s:?}");
    if save {
        if expected != 1 {
            answer += &expected.to_string();
        }
        emit("worlds", s.as_bytes(), answer)
    }
}
fn app_cases() {
    let bad = [
        "null",
        "{}",
        "{\"world\":\"exact-game-plant-life\"}",
        "{\"garden\":\"exact-game-plant-life\"}",
        "{\"world\":\"exact-game-plant-life\",\"extra\":\"exact-game-drift\"}",
        "[\"exact-game-plant-life\"]",
        "{\"world\":42}",
        "{\"world\":\"\"}",
        "{\"world\":\"9bad\"}",
        "{\"world\":\"exact-game-\"}",
        r#"{"world":12,"wor\u006cd":"  exact-game-aa "}"#,
        r#"{"world":null}"#,
        r#"{"world":{"world":"x"}}"#,
    ];
    for v in bad {
        app_case(&format!("{{\"worlds\":{v}}}"), true);
    }
    for s in [
        "{}",
        "null",
        "{}{}",
        "{\"worlds\":{}",
        "{\"worlds\":1,\"worlds\":null}",
        r#"{"wor\u006cds":{"world":"\u2003test\t"}}"#,
        r#"{"x":{"worlds":{"world":"9bad"}}}"#,
        // Keys at the six-byte key buffer, nested values, and objects after
        // the worlds object closes.
        r#"{"worlds":{"worlds":"exact-game-a"}}"#,
        r#"{"worldsX":{"world":"exact-game-a"}}"#,
        r#"{"worlds":{"worldx":"exact-game-a"}}"#,
        r#"{"worlds":{"worl":"exact-game-a"}}"#,
        r#"{"worlds":{"world":{"a":1}}}"#,
        r#"{"worlds":{"world":{"a":1,"b":2}}}"#,
        r#"{"worlds":{"world":["a",{"b":1}]}}"#,
        r#"{"worlds":{"world":"exact-game-a"},"x":{"y":1,"z":2}}"#,
        r#"{"worlds":{"world":"exact-game-a"},"x":{"world":"q"}}"#,
        r#"{"worlds":{"world":"exact-game-a","other":{"q":1}}}"#,
        r#"{"worlds":{"world":"exact-game-a"}}"#,
        r#"{"worlds":{"world":"exact-game-a"},"worlds":{"world":{"x":{}}}}"#,
        // A nested object closes before the next worlds key.
        r#"{"worlds":{"world":{"a":1},"other":"x"}}"#,
        r#"{"worlds":{"x":{},"world":"exact-game-a"}}"#,
        r#"{"worlds":{"x":[{}],"world":"exact-game-a"}}"#,
    ] {
        app_case(s, true);
    }
    let mut state = 0x3723_u64;
    let mut total = 0;
    for i in 0..1000000 {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
        let key = ["world", "garden", "world", "wor\\u006cd"][i % 4];
        let suffix = if i % 13 == 0 { "x" } else { "" };
        let v = bad[(state >> 16) as usize % bad.len()];
        let value = format!(
            r#"{{"worlds":{v},"worlds":{{"{key}":"exact-game-{state}"}},"extra":[null,{v}]}}{suffix}"#
        );
        app_case(&value, false);
        total += 1;
    }
    eprintln!("COUNT app_json {total}");
}
