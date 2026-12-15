fn main() {
    let mut handler = HarnessData::new(Options::offline(None));
    for src in ["session", "", "bogus"] {
        let error = handler.call(src, &[]).err().unwrap_or_default();
        println!(
            "ha_selectcase(src: b\"{src}\",expected: b\"{}\")",
            bytes(&error)
        );
    }
    key_edges();
    examples();
    extra();
    completions();
    let mut seed = 42u32;
    let mut inputs = vec!["", "X", "openrouter", "openai", "anthropic", "ollama"]
        .into_iter()
        .map(String::from)
        .collect::<Vec<_>>();
    for n in 1..10 {
        inputs.push(
            (0..n)
                .map(|_| {
                    seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                    (97 + ((seed >> 16) % 4) as u8) as char
                })
                .collect(),
        );
    }
    for s in &inputs {
        let result = harness_terminal::keys::var_for(s).map_or(0, |v| {
            harness_terminal::keys::NAMES
                .iter()
                .position(|k| *k == v)
                .unwrap()
                + 1
        });
        let bytes = s
            .as_bytes()
            .iter()
            .map(|b| format!("\\x{b:02x}"))
            .collect::<String>();
        println!("ha_provider(s: b\"{}\")=={}", bytes, result);
    }
}
use exact_plan::Value;
use exact_terminal::CallHandler;
use harness_terminal::{keys, HarnessData, Options};
fn bytes(s: &str) -> String {
    s.bytes().map(|x| format!("\\x{x:02x}")).collect()
}
fn examples() {
    for (s, key) in [
        ("secretsecret", "secret"),
        ("é test", "é"),
        ("", ""),
        ("plain", "x"),
        ("a-b-a", "a"),
    ] {
        let val = keys::scrub(s, &[key.into()]);
        println!(
            "ha_redact(s: b\"{}\", secret: b\"{}\", expected: b\"{}\")",
            bytes(s),
            bytes(key),
            bytes(&val)
        );
    }
    let dir = std::env::current_dir().unwrap().join("key-fixture");
    std::fs::create_dir_all(&dir).unwrap();
    for old in [
        "# note\nexport X='abc'\nY=1\nX=2",
        "other\r\nX=old\nX=again",
        "X=3\r\n# X=4\n",
        "",
        "\n",
        "Z=0\n",
        "Y=1\r",
        "X\nY=1",
    ] {
        for value in ["", "v", "new"] {
            std::fs::write(dir.join("keys"), old).unwrap();
            keys::write_line(&dir, "X", value).unwrap();
            let expected = std::fs::read_to_string(dir.join("keys")).unwrap();
            println!(
                "ha_rewrite(old: b\"{}\", value: b\"{value}\", expected: b\"{}\")",
                bytes(old),
                bytes(&expected)
            );
        }
    }
    for (i, prompt) in [
        "hello",
        "run ls -la",
        "run echo attr-test",
        "/stress 80",
        "/clear",
        "/help",
        "/model mock-fast",
        "/diff",
        "/unicode",
        "/ascii",
        "/not-real",
        "after-tab",
        "hello before clear",
        "",
    ]
    .iter()
    .enumerate()
    {
        let mut data = HarnessData::new(Options::offline(None));
        let mut acts = vec![(1, "submit", *prompt, "")];
        if i == 1 || i == 2 {
            acts.push((1, "submit", "duplicate", ""));
            acts.push((2, "setModel", "mock-fast", ""));
            acts.push((3, "submit", "queued", ""));
            acts.push((4, "approve", "appr-0", "yes"));
            if i == 1 {
                acts.push((5, "approve", "appr-4", "yes"))
            } else {
                acts.push((5, "interrupt", "", ""))
            }
        }
        let mut steps = String::new();
        for (seq, kind, a, arg) in acts {
            let input = [
                Value::str("inline"),
                Value::str("1"),
                Value::Unit,
                Value::Number(seq as f64),
                Value::str(kind),
                Value::str(a),
                Value::str(arg),
            ];
            let Value::Record(r) = data.call("session", &input).unwrap() else {
                panic!()
            };
            if i == 0 {
                assert!(data
                    .entry_models()
                    .iter()
                    .any(|(kind, model)| kind == "assistant" && model == "mock"));
            }
            steps.push_str(&format!("{seq}\\x00{kind}\\x00{a}\\x00{arg}\\x00"));
            let Value::List(q) = &r[12] else { panic!() };
            let Value::Record(approval) = &r[8] else {
                panic!()
            };
            let busy = approval[0].as_str().unwrap() != "";
            let Value::List(entries) = &r[7] else {
                panic!()
            };
            let mut summary = String::new();
            for v in entries.iter() {
                let Value::Record(e) = v else { panic!() };
                for j in [0, 1, 3, 4, 5] {
                    summary.push_str(e[j].as_str().unwrap());
                    summary.push('\0')
                }
            }
            let digest = summary
                .bytes()
                .fold(0u32, |h, c| h.wrapping_mul(31).wrapping_add(c as u32));
            println!("ha_trace(steps: b\"{steps}\", entries: {}, retired: {}, busy: {busy}, model: b\"{}\", queued: {}, tin: {}, tout: {}, epoch: {}, digest: {digest})",data.entry_count(),data.retired_count(),data.active_model(),q.len(),r[5].as_number().unwrap(),r[6].as_number().unwrap(),r[13].as_number().unwrap());
        }
    }
}
fn extra() {
    let mut d = HarnessData::new(Options::offline(None));
    let Value::Record(r) = d
        .call(
            "session",
            &[
                Value::str("inline"),
                Value::str("1"),
                Value::Unit,
                Value::Number(1.0),
                Value::str("submit"),
                Value::str("/image"),
                Value::str(""),
            ],
        )
        .unwrap()
    else {
        panic!()
    };
    let Value::List(entries) = &r[7] else {
        panic!()
    };
    let path = entries
        .iter()
        .find_map(|e| {
            if let Value::Record(f) = e {
                f[7].as_str().filter(|s| !s.is_empty())
            } else {
                None
            }
        })
        .unwrap();
    let png = std::fs::read(path).unwrap();
    std::fs::remove_file(path).unwrap();
    let mut decoder = png::Decoder::new(std::io::Cursor::new(png))
        .read_info()
        .unwrap();
    let mut pixels = [0; 1536];
    let info = decoder.next_frame(&mut pixels).unwrap();
    assert_eq!(
        (info.width, info.height, info.buffer_size()),
        (32, 16, 1536)
    );
    let hash = pixels
        .iter()
        .fold(0u32, |h, x| h.wrapping_mul(31).wrapping_add(*x as u32));
    println!("ha_pixels(expected: {hash})");
    let dir = std::env::current_dir().unwrap().join("key-fixture");
    for (file, env) in [
        (
            "export OPENAI_API_KEY='fixture1'\nOPENAI_API_KEY=fixture2",
            " ",
        ),
        ("OPENAI_API_KEY=value1", " value2 "),
        ("OPENAI_API_KEY=\"fixture\"\nOPENAI_API_KEY=  ", ""),
        ("# comment", ""),
        ("OPENAI_API_KEY='abcdef'", ""),
        ("OPENAI_API_KEY=\"abcdef\"", ""),
        ("OPENAI_API_KEY=abcdefg\nOPENAI_API_KEY", ""),
        ("OPENAI_API_KEY=abcdefg\nOPENAI_API_KEY='\"'", ""),
    ] {
        std::fs::write(dir.join("keys"), file).unwrap();
        std::env::set_var("OPENAI_API_KEY", env);
        let keys = keys::Keys::load(Some(dir.clone()));
        let answer = keys.secrets().join("");
        println!(
            "ha_loaded(file: b\"{}\", env: b\"{}\", expected: b\"{}\")",
            bytes(file),
            bytes(env),
            bytes(&answer)
        );
    }
    std::env::remove_var("OPENAI_API_KEY");
    let mut keys = keys::Keys::default();
    for (name, value) in [
        ("Z", "fixture"),
        ("A", "second"),
        ("B", "short"),
        ("OLLAMA_HOST", "localhost"),
        ("Z", "change"),
    ] {
        keys.set(name, value).unwrap();
    }
    let list = keys.secrets();
    println!(
        "ha_ordered(first: b\"{}\", second: b\"{}\")",
        list[0], list[1]
    );
    // Arbitrary set sequences: names and secrets in Keys order.
    for ops in [
        &[("Z", "zzzzzz"), ("A", "aaaaaa")][..],
        &[
            ("B", "bbbbbbb"),
            ("A", "short"),
            ("C", "cccccc"),
            ("B", ""),
            ("A", "aaaaaaa"),
        ],
        &[("M", "mmmmmm"), ("M", "nnnnnn"), ("A", ""), ("N", "")],
    ] {
        let mut keys = keys::Keys::default();
        let mut encoded = vec![];
        for (name, value) in ops {
            keys.set(name, value).unwrap();
            for s in [name, value] {
                encoded.push(1);
                encoded.extend(u32::try_from(s.len()).unwrap().to_le_bytes());
                encoded.extend(s.as_bytes());
            }
        }
        let debug = format!("{keys:?}");
        let inner = debug.split_once('[').unwrap().1.split_once(']').unwrap().0;
        let names: Vec<&str> = inner
            .split(", ")
            .filter(|n| !n.is_empty())
            .map(|n| n.trim_matches('"'))
            .collect();
        let list = |items: &[&str]| {
            let mut b = vec![4u8];
            for s in items {
                b.push(1);
                b.extend(u32::try_from(s.len()).unwrap().to_le_bytes());
                b.extend(s.as_bytes());
            }
            b.push(0);
            b.iter().map(|x| format!("\\x{x:02x}")).collect::<String>()
        };
        let secrets = keys.secrets();
        let secrets: Vec<&str> = secrets.iter().map(|s| s.as_str()).collect();
        let ops = encoded.iter().map(|x| format!("\\x{x:02x}")).collect::<String>();
        println!(
            "ha_setcase(ops: b\"{ops}\", names: b\"{}\", values: b\"{}\")",
            list(&names),
            list(&secrets)
        );
    }
}
fn completions() {
    let mut d = HarnessData::new(Options::offline(None));
    d.clone().push_background_notice("done");
    println!(
        "ha_wake(first: {},second: {},entries: {})",
        d.poll_changed(),
        d.poll_changed(),
        d.entry_count()
    );
    for (i, (provider, value)) in [("openai", "fixture"), ("openai", ""), ("unknown", "test")]
        .iter()
        .enumerate()
    {
        let Value::Record(r) = d
            .call(
                "session",
                &[
                    Value::str("inline"),
                    Value::str(""),
                    Value::Unit,
                    Value::Number((i + 1) as f64),
                    Value::str("setKey"),
                    Value::str(*provider),
                    Value::str(*value),
                ],
            )
            .unwrap()
        else {
            panic!()
        };
        let Value::List(models) = &r[10] else {
            panic!()
        };
        let Value::Record(oai) = &models[3] else {
            panic!()
        };
        println!("ha_keycase(provider: b\"{provider}\",value: b\"{value}\",available: {},expected: b\"{}\")", matches!(oai[3],Value::Bool(true)),bytes(r[9].as_str().unwrap()));
    }
    for s in [
        "",
        "hello",
        "  hi\nthere ",
        "hi\n\n```rs\nlet a = 0;\n```\n\nnext",
        "**bold**",
    ] {
        let mut b = vec![4u8];
        for block in harness_terminal::markdown_to_blocks(s) {
            b.push(3);
            for field in [block.id, block.kind, block.lang, block.body] {
                b.push(1);
                b.extend((u32::try_from(field.len()).unwrap()).to_le_bytes());
                b.extend(field.as_bytes());
            }
            b.push(0)
        }
        b.push(0);
        let expected = b.iter().map(|v| format!("\\x{v:02x}")).collect::<String>();
        println!(
            "ha_blockcase(s: b\"{}\",expected: b\"{expected}\")",
            bytes(s)
        );
    }
}

fn key_edges() {
    for (i, key) in keys::NAMES.iter().enumerate() {
        println!("ha_namecase(id: {},expected: b\"{key}\")", i + 1);
    }
    let old = std::env::var_os("HOME");
    for h in ["", "/", "/example", "with slash/"] {
        std::env::set_var("HOME", h);
        let dir = keys::default_dir().unwrap_or_default();
        println!(
            "ha_homecase(home: b\"{h}\",expected: b\"{}\")",
            dir.display()
        );
    }
    if let Some(h) = old {
        std::env::set_var("HOME", h);
    } else {
        std::env::remove_var("HOME");
    }
    for (status, path, dir) in [
        (21, "fixture-file", "fixture-file"),
        (22, "fixture-dir/keys", "fixture-dir"),
    ] {
        if status == 21 {
            std::fs::write(path, "").unwrap();
        } else {
            std::fs::create_dir_all(path).unwrap();
        }
        let mut m = keys::Keys::load(Some(dir.into()));
        let msg = m.set("A", "fixture").unwrap_err();
        assert!(m.has("A"));
        let reason = msg.split_once(": ").unwrap().1;
        println!(
            "ha_errorcase(status: {status},path: b\"{path}\",reason: b\"{}\",expected: b\"{}\")",
            bytes(reason),
            bytes(&msg)
        );
    }
    for (s, k) in [("xyxyxy", "xy"), ("a", "a"), ("noop", ""), ("éé", "é")] {
        let keys = vec![k.to_string(), "redacted".into()];
        let mut b = vec![];
        for secret in &keys {
            b.push(1);
            b.extend((u32::try_from(secret.len()).unwrap()).to_le_bytes());
            b.extend(secret.as_bytes());
        }
        let encoded = b.iter().map(|x| format!("\\x{x:02x}")).collect::<String>();
        println!(
            "ha_manycase(s: b\"{}\",keys: b\"{encoded}\",expected: b\"{}\")",
            bytes(s),
            bytes(&keys::scrub(s, &keys))
        );
    }
    // The empty key last leaves exactly one five-byte record header.
    let keys = vec!["xy".to_string(), String::new()];
    println!(
        "ha_manycase(s: b\"xyz\",keys: b\"\\x01\\x02\\x00\\x00\\x00xy\\x01\\x00\\x00\\x00\\x00\",expected: b\"{}\")",
        bytes(&keys::scrub("xyz", &keys))
    );
}
