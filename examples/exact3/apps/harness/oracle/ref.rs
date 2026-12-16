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
    session_scripts();
    session_directed();
    stress_counts();
    examples();
    extra();
    blocks_by_segment();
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
extern crate exact_markdown;
/// Hash the whole view in the K wire encoding. K defers the Markdown blocks
/// of assistant replies and help notices to the adapter, so those block
/// lists hash as the bare deferral tag 11 on both sides.
fn view_hash(v: &Value, image: &str, help: bool) -> u32 {
    fn enc(v: &Value, image: &str, help: bool, b: &mut Vec<u8>) {
        match v {
            Value::Number(x) => {
                b.push(2);
                b.extend(x.to_le_bytes());
            }
            Value::Bool(x) => b.push(if *x { 6 } else { 5 }),
            Value::List(items) | Value::Record(items) => {
                let record = matches!(v, Value::Record(_));
                b.push(if record { 3 } else { 4 });
                let deferred = record
                    && items.len() == 9
                    && matches!(items[8], Value::List(_))
                    && (items[1].as_str() == Some("assistant")
                        || (help && items[1].as_str() == Some("notice")));
                for (j, item) in items.iter().enumerate() {
                    if deferred && j == 8 {
                        b.push(11);
                    } else {
                        enc(item, image, help, b)
                    }
                }
                b.push(0)
            }
            _ => {
                if let Some(s) = v.as_str() {
                    let s = if image.is_empty() {
                        s.to_string()
                    } else {
                        s.replace(image, "IMAGE")
                    };
                    b.push(1);
                    b.extend(u32::try_from(s.len()).unwrap().to_le_bytes());
                    b.extend(s.as_bytes())
                } else {
                    b.push(7)
                }
            }
        }
    }
    let mut b = vec![];
    enc(v, image, help, &mut b);
    b.iter()
        .fold(0u32, |h, c| h.wrapping_mul(31).wrapping_add(*c as u32))
}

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
        "/image",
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
            let view = data.call("session", &input).unwrap();
            let Value::Record(r) = &view else { panic!() };
            if i == 0 {
                assert!(data
                    .entry_models()
                    .iter()
                    .any(|(kind, model)| kind == "assistant" && model == "mock"));
            }
            println!("#adapter entry_models {i} {seq} {:?}", data.entry_models());
            steps.push_str(&format!("{seq}\\x00{kind}\\x00{a}\\x00{arg}\\x00"));
            let Value::List(q) = &r[12] else { panic!() };
            let Value::Record(approval) = &r[8] else {
                panic!()
            };
            let busy = approval[0].as_str().unwrap() != "";
            let Value::List(entries) = &r[7] else {
                panic!()
            };
            // The image file name holds this process id: compare it as IMAGE.
            let image = entries
                .iter()
                .find_map(|e| match e {
                    Value::Record(f) if f[1].as_str() == Some("image") => f[7].as_str(),
                    _ => None,
                })
                .unwrap_or("");
            if !image.is_empty() {
                let _ = std::fs::remove_file(image);
            }
            let mut summary = String::new();
            for v in entries.iter() {
                let Value::Record(e) = v else { panic!() };
                for j in [0, 1, 3, 4, 5] {
                    let field = e[j].as_str().unwrap();
                    if image.is_empty() {
                        summary.push_str(field)
                    } else {
                        summary.push_str(&field.replace(image, "IMAGE"))
                    }
                    summary.push('\0')
                }
            }
            let digest = summary
                .bytes()
                .fold(0u32, |h, c| h.wrapping_mul(31).wrapping_add(c as u32));
            let whole = view_hash(&view, image, *prompt == "/help");
            println!("ha_trace(steps: b\"{steps}\", entries: {}, retired: {}, busy: {busy}, model: b\"{}\", queued: {}, tin: {}, tout: {}, epoch: {}, digest: {digest}, whole: {whole})",data.entry_count(),data.retired_count(),data.active_model(),q.len(),r[5].as_number().unwrap(),r[6].as_number().unwrap(),r[13].as_number().unwrap());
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
        // '#adapter' lines are read only through the adapter: they make the
        // answers of has and entry_models visible to the answer swap.
        println!("#adapter has {status} {} {}", m.has("A"), m.has("Z"));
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

/// Seeded session scripts through the public HarnessData. Each step is a
/// type byte (0 session call, 1 background notice, 2 poll), a mode byte
/// (1 fullscreen), the sequence number and four length-prefixed strings:
/// printed, kind, text and argument. A call chains the hash of its whole
/// view, where every assistant and notice entry keeps only the deferral tag
/// 11 for its blocks. A poll chains its flag.
fn session_scripts() {
    for name in keys::NAMES {
        std::env::remove_var(name);
    }
    let prompts = [
        "hello", "run ls", "run echo x", "bash it", "please approve", "/help", "/clear", "/diff",
        "/unicode", "/ascii", "/image", "/stress 3", "/stress 0", "/stress abc", "/model mock-fast",
        "/model openai/default", "/model", "/key", "/nope", "", "  hi  ", "use sk-123456 now",
        "abcdef twice abcdef",
    ];
    let printed = ["", "1", "2", "3", "5", "0", "01", "x", "4294967295", "4294967296"];
    let models = ["mock", "mock-fast", "anthropic/default", "openai/default", "nope"];
    let providers = ["openai", "anthropic", "openrouter", "bogus"];
    let values = ["sk-123456", "", " short ", "abcdef", "  x  "];
    let notices = ["background done", "**bold** note", ""];
    let mut seed = 0x2545f491u32;
    let mut next = |n: u32| {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        seed % n
    };
    for script in 0..40 {
        let data = HarnessData::new(Options::offline(None));
        let mut steps = vec![];
        let mut hash = 0u32;
        let mut seq = 0i64;
        let mut images: Vec<String> = vec![];
        let count = if script % 10 == 9 { 120 } else { 30 };
        for _ in 0..count {
            let pick = next(20);
            let kind_of = if pick < 2 { 1 } else if pick < 4 { 2 } else { 0 };
            let mode = next(4) == 0;
            seq += [1, 1, 1, 0, -1, 2][next(6) as usize];
            let seq_byte = seq.clamp(0, 255);
            let p = printed[next(printed.len() as u32) as usize];
            let (kind, a, arg) = match next(10) {
                0..=4 => ("submit", prompts[next(prompts.len() as u32) as usize].to_string(), ""),
                5 => ("approve", format!("appr-{}", next(8)), ["yes", "no", "always", ""][next(4) as usize]),
                6 => ("interrupt", String::new(), ""),
                7 => ("setModel", models[next(models.len() as u32) as usize].to_string(), ""),
                8 => ("setKey", providers[next(4) as usize].to_string(), values[next(values.len() as u32) as usize]),
                _ => ("bogus", "x".to_string(), ""),
            };
            let note = notices[next(3) as usize];
            steps.extend([kind_of, mode as u8, seq_byte as u8]);
            for t in [p, kind, if kind_of == 1 { note } else { &a }, arg] {
                steps.push(t.len() as u8);
                steps.extend(t.as_bytes());
            }
            match kind_of {
                1 => data.push_background_notice(note),
                2 => {
                    let mut d = data.clone();
                    hash = hash.wrapping_mul(31).wrapping_add(d.poll_changed() as u32);
                }
                _ => {
                    let input = [
                        Value::str(if mode { "fullscreen" } else { "inline" }),
                        Value::str(p),
                        Value::Unit,
                        Value::Number(seq_byte as f64),
                        Value::str(kind),
                        Value::str(&a),
                        Value::str(arg),
                    ];
                    let mut d = data.clone();
                    let view = d.call("session", &input).unwrap();
                    let Value::Record(r) = &view else { panic!() };
                    let Value::List(entries) = &r[7] else { panic!() };
                    for e in entries.iter() {
                        if let Value::Record(f) = e {
                            let path = f[7].as_str().unwrap_or("");
                            if f[1].as_str() == Some("image") && !images.iter().any(|x| x == path) {
                                let _ = std::fs::remove_file(path);
                                images.push(path.to_string());
                            }
                        }
                    }
                    hash = session_hash(hash, &view, &images);
                }
            }
        }
        println!(
            "ha_play(steps: b\"{}\",expected: {hash})",
            steps.iter().map(|x| format!("\\x{x:02x}")).collect::<String>()
        );
    }
}

/// K defers the Markdown of assistant and notice entries to the adapter.
/// Both sides compare such blocks as one Markdown text: text and code
/// blocks written back as Markdown, checked to render to the same blocks.
/// A list holding any other kind of block is compared in full.
fn md_of(list: &Value) -> Option<String> {
    let Value::List(blocks) = list else { return None };
    let mut parts = vec![];
    let mut fields = vec![];
    for block in blocks.iter() {
        let Value::Record(f) = block else { return None };
        let f: Vec<&str> = f.iter().map(|x| x.as_str().unwrap()).collect();
        match f[1] {
            "text" => parts.push(f[3].to_string()),
            "code" => parts.push(format!("```{}\n{}\n```", f[2], f[3])),
            _ => return None,
        }
        fields.push(f.iter().map(|x| x.to_string()).collect::<Vec<_>>());
    }
    let md = parts.join("\n\n");
    let again: Vec<Vec<String>> = harness_terminal::markdown_to_blocks(&md)
        .into_iter()
        .map(|b| vec![b.id, b.kind, b.lang, b.body])
        .collect();
    assert_eq!(again, fields, "blocks do not round-trip through {md:?}");
    Some(md)
}

fn session_hash(h: u32, v: &Value, images: &[String]) -> u32 {
    fn enc(v: &Value, images: &[String], b: &mut Vec<u8>) {
        match v {
            Value::Number(x) => {
                b.push(2);
                b.extend(x.to_le_bytes());
            }
            Value::Bool(x) => b.push(if *x { 6 } else { 5 }),
            Value::List(items) | Value::Record(items) => {
                let record = matches!(v, Value::Record(_));
                b.push(if record { 3 } else { 4 });
                let deferred = record
                    && items.len() == 9
                    && matches!(items[8], Value::List(_))
                    && matches!(items[1].as_str(), Some("assistant" | "notice"));
                for (j, item) in items.iter().enumerate() {
                    match (deferred && j == 8).then(|| md_of(item)).flatten() {
                        Some(md) => {
                            b.push(11);
                            enc(&Value::str(&md), images, b)
                        }
                        _ => enc(item, images, b),
                    }
                }
                b.push(0)
            }
            _ => {
                if let Some(s) = v.as_str() {
                    let mut s = s.to_string();
                    for image in images {
                        s = s.replace(image.as_str(), "IMAGE");
                    }
                    b.push(1);
                    b.extend(u32::try_from(s.len()).unwrap().to_le_bytes());
                    b.extend(s.as_bytes())
                } else {
                    b.push(7)
                }
            }
        }
    }
    let mut b = vec![];
    enc(v, images, &mut b);
    b.iter()
        .fold(h, |h, c| h.wrapping_mul(31).wrapping_add(*c as u32))
}

fn blocks_wire(s: &str) -> String {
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
    b.iter().map(|v| format!("\\x{v:02x}")).collect()
}

/// Each document is cut by the Rust segmenter. The K input is one
/// (tag, label, body) triple per segment, as the adapter builds it from the
/// K segmenter; the answer is Rust markdown_to_blocks on the whole document.
fn blocks_by_segment() {
    use exact_markdown::Segment;
    let docs = [
        "![A cat](cat.png)",
        "![Clip](movie.mp4)",
        "![](<my file.png>)",
        "https://www.youtube.com/watch?v=dQw4w9WgXcQ",
        "[Talk](https://youtu.be/abc123)",
        "| a | b |\n|---|---|\n| 1 | **2** |\n| \u{fc}n\u{ef} | x |",
        "| a | b | c |\n|---|---|---|\n| 1 |\n| 1 | 2 | 3 |",
        "| h |\n|---|\n| `code` |",
        "```exact-chart\n{\"a\":1}\n\n\n```",
        "```widget\nbody\n",
        "```x3wd\n```",
        "intro\n\n![x](y.png)\n\nmid\n\n| h |\n|---|\n| v |\n\nend",
        "  ```py\n  x\n  ```\n",
        "text\n```rs\ncode\n\n",
        "```",
        "```\n```",
        "a\n```\n\n\n",
        "a\n\n```\nb",
        "a\r\n```x\r\nb\r\n```\r\nc",
        "a\r\n\r\nb\r\nc\r\n",
        "x\ry\r\n\r",
        "```\r\nb\r\r\n\r\n```",
        "```\r\n\r\n\r\n",
        "```\nb\r",
        "t\r\n```\r\n```\r\n",
        "```\r\na\r\nb\r\n```",
        "x\r\n\r\n```exact-chart\r\n{}\r\n[]\r\n```\r\n",
        "```  rs  \nx\n```",
        "```x\ny\n``` trailing\nafter",
        "```a\n1\n```\n```b\n2\n```",
        "x\u{a0}",
        "\u{a0}y\u{85}",
        "\u{3000}z\u{2003}\n\n```\n\u{a0}\n```\n\u{1680}w\u{1680}",
        "\u{20ac}\u{a0}",
        "\ttab\n",
        "- item\n  ```\n  in list\n  ```\n",
        "> quote\n> ```\n> q\n> ```",
        "para\n\n\n\n",
        "",
        "\n\n",
    ];
    for doc in docs {
        let mut segs = vec![];
        let mut push = |tag: u8, label: &str, body: &str| {
            segs.push(tag);
            for x in [label, body] {
                segs.extend(u32::try_from(x.len()).unwrap().to_le_bytes());
                segs.extend(x.as_bytes());
            }
        };
        for seg in exact_markdown::segments(doc, 0) {
            match seg {
                Segment::Text(raw) => push(b'T', "", raw),
                Segment::Fence { lang, body, .. } => push(b'F', lang, body),
                Segment::Widget { kind, body, .. } => push(b'W', kind, body),
                Segment::Image { caption, src } => push(b'I', caption, &src),
                Segment::Video { caption, src } => push(b'V', caption, &src),
                Segment::Embed { caption, embed } => push(b'E', caption, &embed.url),
                Segment::Table { rows } => {
                    let mut cells = String::new();
                    for row in rows {
                        for c in row {
                            cells.push_str(&exact_markdown::plain(c));
                            cells.push('\0');
                        }
                        cells.push('\n');
                    }
                    push(b'A', "", &cells)
                }
            }
        }
        let segs = segs.iter().map(|v| format!("\\x{v:02x}")).collect::<String>();
        println!("ha_segcase(segs: b\"{segs}\",expected: b\"{}\")", blocks_wire(doc));
    }
}

/// Directed sessions for the printed-ID memo: a retire blocked by a pending
/// tool, the same ID again after approval, and an empty, invalid or
/// overflowing ID in between. Steps are (printed, kind, a1, a2) calls.
/// The number of entries /stress adds for each argument, and selected
/// lines of /stress 1000, from the public view.
fn stress_counts() {
    for arg in [
        "", "+", "+5", "5", "9", "0", "-1", "1a", "/", ":", "2000", "2001", "1999",
        "18446744073709551615", "18446744073709551616", "99999999999999999999", "+0",
        "00012", "++5",
    ] {
        let data = HarnessData::new(Options::offline(None));
        let before = data.entry_count();
        let mut d = data.clone();
        let input = [
            Value::str("inline"), Value::str(""), Value::Unit, Value::Number(1.0),
            Value::str("submit"), Value::str(&format!("/stress {arg}")), Value::str(""),
        ];
        d.call("session", &input).unwrap();
        println!("ha_stresscase(s: b\"{}\",n: {})", bytes(arg), data.entry_count() - before);
    }
    let data = HarnessData::new(Options::offline(None));
    let mut d = data.clone();
    let input = [
        Value::str("fullscreen"), Value::str(""), Value::Unit, Value::Number(1.0),
        Value::str("submit"), Value::str("/stress 1000"), Value::str(""),
    ];
    let view = d.call("session", &input).unwrap();
    let Value::Record(r) = &view else { panic!() };
    let Value::List(entries) = &r[7] else { panic!() };
    for i in [1, 9, 10, 99, 100, 999, 1000] {
        let Value::Record(f) = &entries[i] else { panic!() };
        let Value::List(blocks) = &f[8] else { panic!() };
        let Value::Record(b) = &blocks[0] else { panic!() };
        println!("ha_stressline(i: {i},text: b\"{}\")", bytes(b[3].as_str().unwrap()));
    }
}

fn session_directed() {
    let between = [
        "", "abc", "03", "3a", "3/", "3:", "0", "4294967295", "4294967296", "42949672960",
        "4294967290", "9999999999",
    ];
    let mut scripts: Vec<Vec<(&str, &str, &str, &str)>> = vec![vec![
        ("", "submit", "run ls", ""),
        ("3", "submit", "hello", ""),
        ("3", "approve", "appr-4", "yes"),
        ("3", "submit", "x", ""),
        ("", "bogus", "", ""),
        ("3", "bogus", "", ""),
        ("abc", "bogus", "", ""),
        ("3", "bogus", "", ""),
    ]];
    scripts.push(vec![
        ("", "submit", "hello", ""),
        ("", "submit", "world", ""),
        ("4", "bogus", "", ""),
        ("", "submit", "again", ""),
        ("", "submit", "more", ""),
        ("9", "bogus", "", ""),
        ("", "submit", "ten", ""),
        ("10", "submit", "eleven", ""),
        ("011", "submit", "twelve", ""),
        ("13", "bogus", "", ""),
        ("19", "bogus", "", ""),
    ]);
    // Approval "always" finishes later tool turns at once.
    scripts.push(vec![
        ("", "submit", "run ls", ""),
        ("", "approve", "appr-4", "always"),
        ("", "submit", "bash it", ""),
        ("", "submit", "run pwd", ""),
        ("", "submit", "hello", ""),
    ]);
    // Prompts queued behind a pending tool start one per approval.
    scripts.push(vec![
        ("", "submit", "run ls", ""),
        ("", "submit", "first", ""),
        ("", "submit", "run second", ""),
        ("", "submit", "third", ""),
        ("", "approve", "appr-4", "yes"),
        ("", "approve", "appr-9", "no"),
        ("", "approve", "appr-9", "yes"),
        ("", "submit", "fourth", ""),
        ("", "interrupt", "", ""),
        ("", "submit", "fifth", ""),
    ]);
    // Tool prompts match without case; each is interrupted.
    let mut cases = vec![];
    for prompt in [
        "BASH", "bAsh", "APPROVE", "Run ls", "RUN ls", "run ", "bash", "approve", "Zbash",
        "@bash", "[bash", "run  spaced ", "bas", "Bash\u{e9}",
    ] {
        cases.push(("", "submit", prompt, ""));
        cases.push(("", "interrupt", "", ""));
    }
    scripts.push(cases);
    for p in between {
        scripts.push(vec![
            ("", "submit", "run ls", ""),
            ("3", "bogus", "", ""),
            (p, "approve", "appr-4", "no"),
            ("3", "bogus", "", ""),
            ("2", "submit", "/clear", ""),
            ("3", "bogus", "", ""),
        ]);
    }
    for script in scripts {
        let data = HarnessData::new(Options::offline(None));
        let mut steps = vec![];
        let mut hash = 0u32;
        let images: Vec<String> = vec![];
        for (seq, (p, kind, a, arg)) in script.into_iter().enumerate() {
            let seq = seq as u8 + 1;
            steps.extend([0, 0, seq]);
            for t in [p, kind, a, arg] {
                steps.push(t.len() as u8);
                steps.extend(t.as_bytes());
            }
            let input = [
                Value::str("inline"),
                Value::str(p),
                Value::Unit,
                Value::Number(seq as f64),
                Value::str(kind),
                Value::str(a),
                Value::str(arg),
            ];
            let mut d = data.clone();
            let view = d.call("session", &input).unwrap();
            hash = session_hash(hash, &view, &images);
        }
        println!(
            "ha_play(steps: b\"{}\",expected: {hash})",
            steps.iter().map(|x| format!("\\x{x:02x}")).collect::<String>()
        );
    }
}
