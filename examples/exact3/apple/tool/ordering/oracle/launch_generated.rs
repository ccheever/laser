// Generated differential. All projections below are Rust observations,
// independent of the K library under test.
#[allow(dead_code, unused_imports)]
mod abi {
    include!(concat!(env!("ORDER_LIB"), "/launch-abi/launch_check.rs"));
}

fn observe(value: Value, id: &str, flags: u32, expected: &mut Vec<u8>) {
    let code = match launch_link(&value) {
        Ok(b) => u8::from(b),
        Err(e) if e.to_string().contains("must be an object") => 2,
        Err(_) => 3,
    };
    expected.push(code);
    let names = worlds(&value);
    expected.push(u8::from(names.is_err()));
    expected.extend([0; 4]);
    match names {
        Err(e) => expected.extend(e.to_string().as_bytes()),
        Ok(rows) => {
            for (k, v) in rows {
                for (tag, word) in [(1, k), (2, v)] {
                    expected.push(tag);
                    expected.extend((word.len() as u32).to_le_bytes());
                    expected.extend(word.as_bytes());
                }
            }
        }
    }
    let size = (expected.len() - 6) as u32;
    expected[2..6].copy_from_slice(&size.to_le_bytes());
    let manifest = contract::Manifest {
        json: value,
        ..Default::default()
    };
    let opts = publication::plist_options(
        id,
        "Hello",
        flags & 1 != 0,
        flags & 2 != 0,
        flags & 4 != 0,
        vec![],
        &manifest,
    );
    expected.extend(exact_apple_stamp::plist::render_info_plist(&opts).as_bytes());
}

fn document(i: u32, seed: u32) -> Vec<u8> {
    let value = match i % 11 {
        0 => "true",
        1 => "false",
        2 => "null",
        3 => r#""false""#,
        4 => "0",
        5 => "[]",
        6 => "{}",
        7 => "true",
        8 => "false",
        9 => r#""a\nb""#,
        _ => "1e-9",
    };
    let surface = match i % 8 {
        0 => "",
        1 => " ",
        2 => r#"a\"b"#,
        3 => "λ",
        4 => r#"\u2003"#,
        _ => "world",
    };
    let pkg = match i % 7 {
        0 => "false",
        1 => r#""""#,
        2 => r#""\t""#,
        3 => r#""λ\nworld""#,
        _ => r#""pkg""#,
    };
    let mut s=match seed%7 {
        0=>format!(r#"{{"apple":{value},"other":{seed}}}"#),
        1=>format!(r#"{{"apple":{{"launchLink":{value}}},"worlds":{{"{surface}":{pkg},"world-{seed}":"game"}}}}"#),
        2=>format!(r#"{{"host":{{"ios":{{"urlSchemes":["a{seed}","A{seed}","exact3","EXACT3",null,"a<&"]}}}},"open_url":{{"schemes":["a{seed}","a{seed}",{value}]}}}}"#),
        3=>format!(r#"{{"other":{{"apple":{{"launchLink":{value}}}}},"worlds":{value},"x":{seed}}}"#),
        4=>format!(r#"{{"apple":{{"launch\u004cink":{value}}},"worlds":{{"x{seed}":"\uD83D\uDE02"}}}}"#),
        5=>format!(r#"{{"properties":{{"worlds":{{"type":"object"}},"apple":{{"properties":{{"launchLink":{{"type":"boolean","default":{value}}}}}}}}},"x":{seed}}}"#),
        _=>format!("{{\n \"worlds\":{{ \"{surface}\":{pkg} }},\r\n \"ignored\":[null,{{\"seed\":{seed}}}] }}"),
    }.into_bytes();
    match i%8192 {
        0..=255=>s=vec![b'"',i as u8,b'"'],
        256..=511=>s=vec![i as u8],
        512..=514=>{let depth=(i%8192-512+126) as usize; s=format!("{}0{}","[".repeat(depth),"]".repeat(depth)).into_bytes();}
        515=>s=br#"{"worlds":{"bad":"\uD800"}}"#.to_vec(),
        516=>s=br#"{"open_url":{"schemes":[""#.iter().copied().chain(std::iter::repeat(b'x').take(8192)).chain(b"\"]}}".iter().copied()).collect(),
        517=>s.clear(),
        _=>{}
    }
    s
}

#[test]
fn generated() {
    let mut output = vec![0; 4096];
    let mut expected = Vec::new();
    let mut seed = 0x1237001u32;
    let mut plan = exact_plan::Plan::default();
    let target = exact_schema::PropId::Target as u16;
    let bypass = std::env::var("ORDER_SKIP").unwrap_or_default();
    let (mut valid, mut invalid, mut scenes, mut schemas, mut grows) = (0, 0, 0, 0, 0);
    for i in 0..1_000_000u32 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let s = document(i, seed);
        let id = format!(
            "{}.A-{}..λ",
            ["org.exact.skeleton", "org.exact3", "org.exact", "dev"][i as usize % 4],
            seed
        );
        expected.clear();
        let mut schema = false;
        match serde_json::from_slice::<Value>(&s) {
            Ok(value) => {
                let link = value.pointer("/properties/apple/properties/launchLink");
                schema = link.is_some_and(|v| v["type"] == "boolean" && v["default"] == true)
                    && value
                        .pointer("/properties/worlds/type")
                        .is_some_and(|v| v == "object");
                observe(value, &id, seed, &mut expected);
                valid += 1;
            }
            Err(_) => invalid += 1,
        }
        let got_schema = if bypass == "schema" {
            false
        } else {
            abi::at_ordering_schema_contract(&s).unwrap()
        };
        assert_eq!(got_schema, schema, "schema {i} {s:?}");
        if schema {
            schemas += 1;
        }
        let read = |dst: &mut [u8]| {
            if bypass == "observe" {
                0
            } else {
                abi::at_ordering_observe(
                    &s,
                    id.as_bytes(),
                    seed & 1 != 0,
                    seed & 2 != 0,
                    seed & 4 != 0,
                    dst,
                )
                .unwrap_or_else(|e| panic!("manifest {i} {s:?} {e:?}"))
            }
        };
        let mut n = read(&mut output);
        if n < 0 {
            assert_eq!(-n, expected.len() as i64, "grow {i} {s:?}");
            output.resize((-n) as usize, 0);
            n = read(&mut output);
            grows += 1;
        }
        assert_eq!(n, expected.len() as i64, "length {i} {s:?}");
        assert_eq!(&output[..n as usize], &expected, "bytes {i} {s:?}");
        let kind = if seed & 1 == 0 {
            exact_plan::BindingKind::Prop
        } else {
            exact_plan::BindingKind::Style
        };
        let prop = if seed & 2 == 0 {
            target
        } else {
            (seed >> 16) as u16
        };
        let binding = [kind as u8, prop as u8, (prop >> 8) as u8];
        plan.bindings.to_mut().clear();
        plan.bindings.to_mut().push(exact_plan::BindingsRow {
            kind,
            id: prop,
            expr: exact_plan::Code { offset: 0, len: 0 },
            written: true,
        });
        let got = if bypass == "scenes" {
            false
        } else {
            abi::at_ordering_scenes(0, false, &[], &binding, target as u32).unwrap()
        };
        assert_eq!(
            got,
            publication::supports_multiple_scenes(&plan),
            "scenes {i} {binding:?}"
        );
        scenes += 1;
    }
    assert!(valid > 0 && invalid > 0 && schemas > 0 && grows > 0);
    let counts =
        json!({"valid":valid,"invalid":invalid,"scenes":scenes,"schemas":schemas,"grows":grows});
    fs::write(
        std::env::var_os("ORDERING_COUNTS").unwrap(),
        counts.to_string(),
    )
    .unwrap();
}
