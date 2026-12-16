// Fixed seed, with failure reports containing the complete byte input.
mod api {
    include!("abi/entries.rs");
}
mod grant {
    include!("abi/grant_text.rs");
}

fn main() {
    let n: usize = std::env::args()
        .nth(1)
        .map(|s| s.parse().unwrap())
        .unwrap_or(1_000_000);
    let mut declarations = [0; 3];
    let mut state = 0x82213647u32;
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../tests/fixtures/account");
    let mut auth = Manifest::read(&root).unwrap().auth().unwrap().unwrap();
    let mut scratch = vec![0u8; 65536];
    let mut result = vec![0u8; 65536];
    // Capture publication diagnostics once per distinct document. Generate
    // fresh spellings by varying whitespace and a shadowed first member.
    let mut documents = Vec::new();
    for extra in [
        json!({}),
        json!({"watch":true}),
        json!({"appz":5}),
        json!({"auth":{"kind":"unknown"}}),
        json!({"widgets":[]}),
        json!({"rust":false}),
        json!({"background_color":"#fff"}),
    ] {
        let mut v = json!({"name":"A","app":{"id":"a.b.c","name":"A"}});
        v.as_object_mut()
            .unwrap()
            .extend(extra.as_object().unwrap().clone());
        let errors = answer(21, v.clone(), "", "").unwrap();
        let wanted = json!([v, "a.b.c", "A", true, errors]).to_string();
        documents.push((v.to_string(), wanted));
    }
    let mut rejected = 0;
    for i in 0..n {
        state = state.wrapping_mul(1664525).wrapping_add(1013904223);
        let tag = state as u8;
        let depth = match i % 997 {
            0 => 127,
            1 => 128,
            _ => (state % 5) as usize,
        };
        let prefix = "[".repeat(depth);
        let suffix = "]".repeat(depth);
        let token = match (state >> 8) % 12 {
            0 => vec![tag],
            1 => vec![34, tag, 34],
            2 => format!(r#""\u{:04x}""#, state >> 16).into_bytes(),
            3 => format!("{}e{}", state, (state >> 16) % 601).into_bytes(),
            4 => format!("{{\"abc\":{},\n\"abc\":{}}}", state, tag).into_bytes(),
            5 => format!("{{\"a\":[false, true, null, {{}}], \"b\":-{state}}}").into_bytes(),
            6 => format!("\"{}\\tß\"", "a".repeat((state >> 16) as usize % 97)).into_bytes(),
            7 => format!("{{\"k\":{}{} }}", state, char::from(tag)).into_bytes(),
            8 => format!("[{state},\n]").into_bytes(),
            9 => format!("{}.{}", state, tag).into_bytes(),
            10 => format!("{state}{}", state.rotate_left(13)).into_bytes(),
            _ => vec![],
        };
        let raw = [prefix.as_bytes(), &token, suffix.as_bytes()].concat();
        let wanted = serde_json::from_slice::<Value>(&raw);
        let size =
            api::cli_manifest_query(27, &raw, b"", b"", b"", false, &mut scratch, &mut result)
                .unwrap();
        let (expected, actual) = match wanted {
            Ok(x) => (x.to_string(), size),
            Err(e) => {
                rejected += 1;
                (e.to_string(), -10 - size)
            }
        };
        assert!(
            actual == expected.len() as i64 && result[..actual as usize] == *expected.as_bytes(),
            "case {i} bytes {raw:?}, Rust {expected}, K {size} {}",
            String::from_utf8_lossy(&result[..actual.clamp(0, 512) as usize])
        );
        let wire;
        let error_answer;
        let (source, reply) = if size < 0 {
            error_answer = json!([
                null,
                "com.exact.probe",
                "Probe",
                true,
                [[
                    "manifest-unreadable",
                    "",
                    null,
                    format!("Repair the manifest JSON: {expected}")
                ]]
            ])
            .to_string();
            (raw.as_slice(), error_answer.as_str())
        } else {
            let (template, reply) = &documents[i % documents.len()];
            wire = format!("{{\n\t\"name\":{state}, {}", &template[1..]);
            (wire.as_bytes(), reply.as_str())
        };
        let count = api::cli_inspect(
            source,
            b"probe",
            1,
            &mut scratch[..source.len()],
            &mut result[..reply.len()],
        )
        .unwrap();
        assert!(
            count == reply.len() as i64 && result[..reply.len()] == *reply.as_bytes(),
            "inspect case {i} {source:?}, Rust {reply}, K {count} {}",
            String::from_utf8_lossy(&result[..reply.len()])
        );
        let label = format!("Train{state}");
        let mut entry =
            json!({"kind":label, "component":"View", "preview":{"data":[state, true, null]}});
        match (state >> 8) % 9 {
            0 => entry["kind"] = json!(""),
            1 => entry["kind"] = json!(format!("A{}", char::from(tag))),
            2 => entry["component"] = json!("_"),
            3 => entry["preview"] = json!([tag]),
            4 => entry["title"] = json!(format!(" x{} ", char::from(tag))),
            5 => entry["extra"] = json!(state),
            _ => {}
        }
        let mut widget = entry.clone();
        widget["families"] = if i % 7 == 0 {
            json!([])
        } else {
            json!(["systemSmall"])
        };
        widget["props"] = json!("P");
        widget["refresh"] = json!("load");
        entry["state"] = json!("State");
        if i % 5 == 1 {
            entry["push"] = json!(i % 3 == 0);
        }
        let watch = if i % 3 == 0 {
            format!("{label}.contract")
        } else {
            format!("x{}{label}.contract", char::from(tag))
        };
        for (index, input) in [
            json!({"widgets":[widget]}),
            json!({"live_activities":[entry]}),
            json!({"watch":{"source":watch,"component":"View"}}),
        ]
        .into_iter()
        .enumerate()
        {
            let op = index as u32 + 1;
            let source = input.to_string();
            let wanted =
                answer(op, input, "", "").map_or_else(|e| format!("!{e}"), |v| v.to_string());
            let actual = api::cli_manifest_query(
                op,
                source.as_bytes(),
                b"",
                b"",
                b"",
                false,
                &mut scratch,
                &mut result,
            )
            .unwrap();
            assert!(
                actual == wanted.len() as i64 && result[..actual as usize] == *wanted.as_bytes(),
                "entry {op} at {i}: {source}, Rust {wanted}, K {actual} {}",
                String::from_utf8_lossy(&result[..actual.clamp(0, 512) as usize])
            );
            declarations[index] += 1;
        }
        let word = format!(
            "{}{state}{}",
            char::from(tag),
            ["", " for x", " for a for ß", "\n\0", " for "][i % 5]
        );
        auth.secret.clone_from(&word);
        let grant = auth.secret_grant();
        let size = grant::cli_auth_manifest_secret_grant(word.as_bytes(), &mut result).unwrap();
        assert_eq!(size, grant.len() as i64, "{word:?}");
        assert_eq!(&result[..grant.len()], grant.as_bytes(), "{word:?}");
        let e = contract::CompileError {
            pass: "app",
            id: if i % 3 == 0 {
                "app-auth-required!"
            } else {
                "app-auth-required"
            }
            .into(),
            message: word,
            span: Default::default(),
            file: None,
            related: Box::new([]),
        };
        let expected = e
            .auth_required_construct()
            .map_or(-1, |s| (e.message.len() - s.len()) as i64);
        assert_eq!(
            grant::cli_compile_error_auth_required_construct(e.id.as_bytes(), e.message.as_bytes())
                .unwrap(),
            expected,
            "{:?}",
            e.message
        );
    }
    assert_eq!(declarations, [n; 3]);
    println!(
        "{n} JSON inputs ({rejected} errors), {n} inspections, {n} secret grants, {n} construct offsets, {n} widgets, {n} activities, {n} watches"
    );
}
