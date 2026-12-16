mod k {
    include!("webmodules.rs");
}
struct Seed(u64);
impl Seed {
    fn draw(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % n as u64) as usize
    }
    fn word<'a>(&mut self, words: &[&'a str]) -> &'a str {
        words[self.draw(words.len())]
    }
}
#[derive(Default)]
struct Results {
    cases: usize,
    different: usize,
    refused: usize,
    first: Option<String>,
}
impl Results {
    fn compare<T: std::fmt::Debug + PartialEq>(
        &mut self,
        input: impl FnOnce() -> String,
        rust: T,
        laser: T,
        refused: bool,
    ) {
        self.cases += 1;
        self.refused += refused as usize;
        if rust != laser {
            self.different += 1;
            self.first
                .get_or_insert_with(|| format!("{}: {rust:?} vs {laser:?}", input()));
        }
    }
    fn report(&self, name: &str) {
        println!(
            "{}",
            json!({"entry":name,"seed":1241,"cases":self.cases,"refused":self.refused,"different":self.different,"first":self.first})
        );
    }
}

// Hosts composed from UTS 46 atoms: mapped, ignored, deviation and
// disallowed scalars, marks, joiners, bidi letters and numbers, dots that
// map to full stops, percent escapes, random scalars and Punycode labels.
fn label(r: &mut Seed) -> String {
    const ATOMS: &[&str] = &[
        "a", "z", "q", "0", "9", "-", "--", "A", "Z", "\u{df}", "\u{3c2}", "\u{e9}", "e\u{301}", "\u{301}",
        "\u{94d}", "\u{915}", "\u{939}", "\u{93f}", "\u{200c}", "\u{200d}", "\u{627}", "\u{628}", "\u{661}",
        "\u{663}", "1", "\u{5e9}", "\u{5d0}", "\u{5b4}", "\u{216b}", "\u{ff46}", "\u{ff21}", "\u{ff0e}",
        "\u{3002}", "\u{ad}", "\u{fffd}", "\u{7f}", "%41", "%c3%a4", "%ff", "%2e", "%", "_", "~", "!",
        "\u{1f600}", "\u{1100}", "\u{1161}", "\u{11a8}", "\u{ac00}", "\u{149}", "\u{fdfa}", "\u{1c5}",
        "\u{130}", "\u{34f}", "\u{1d7d8}", "xn--", "XN--", "ab", "\u{e0001}", "\u{2488}", "\u{644}",
        "\u{64b}", "\u{6f0}", "\u{200f}", "\u{2044}", "\u{a0}", "\u{2028}", "\u{1e9e}", "\u{3a3}",
    ];
    let mut s = String::new();
    match r.draw(10) {
        0 => {
            s.push_str("xn--");
            for _ in 0..r.draw(14) {
                s.push(b"abcdefghijklmnopqrstuvwxyz0123456789-"[r.draw(37)] as char);
            }
        }
        1 => {
            for _ in 0..r.draw(4) + 1 {
                let mut c = r.draw(0x110000) as u32;
                if r.draw(2) == 0 {
                    c %= 0x3000;
                }
                s.push(char::from_u32(c).unwrap_or('\u{fffd}'));
            }
        }
        2..=5 => {
            // Mostly valid scalars, so that most hosts pass and the
            // successful encodings are compared too.
            const VALID: &[&str] = &[
                "a", "k", "z", "7", "-", "\u{e9}", "\u{df}", "\u{3c2}", "\u{4e1c}", "\u{4eac}", "\u{ac00}",
                "\u{627}", "\u{644}", "\u{645}", "\u{5d0}", "\u{5e9}", "\u{915}", "\u{93f}", "\u{94d}",
                "\u{e01}", "\u{430}", "\u{3b1}", "\u{661}", "\u{6f1}", "E", "\u{c9}", "\u{ff41}",
            ];
            for _ in 0..r.draw(6) + 1 {
                s.push_str(r.word(VALID));
            }
        }
        _ => {
            for _ in 0..r.draw(6) + 1 {
                s.push_str(r.word(ATOMS));
            }
        }
    }
    s
}
fn host(r: &mut Seed) -> String {
    let mut parts = vec![];
    // One host in three uses left-to-right scripts only, so the bidi rule
    // leaves it valid and the Punycode output is compared.
    let calm = r.draw(3) == 0;
    for _ in 0..r.draw(4) + 1 {
        let mut l = if calm {
            const LTR: &[&str] = &[
                "a", "k", "z", "7", "-", "\u{e9}", "\u{df}", "\u{3c2}", "\u{4e1c}", "\u{ac00}", "\u{915}",
                "\u{93f}", "\u{e01}", "\u{430}", "\u{3b1}", "E", "\u{c9}", "\u{ff41}", "\u{1100}\u{1161}",
            ];
            (0..r.draw(5) + 1).map(|_| r.word(LTR)).collect()
        } else {
            label(r)
        };
        // Reuse the ASCII form Rust gives a Unicode label so that valid
        // A-labels, including RTL and joiner labels, reach the decoder.
        if r.draw(3) == 0 {
            if let Some(h) = url::Url::parse(&format!("https://{l}")).ok().and_then(|u| u.host_str().map(str::to_owned)) {
                if r.draw(2) == 0 {
                    l = h.to_ascii_uppercase();
                } else {
                    l = h;
                }
            }
        }
        parts.push(l);
    }
    let mut h = parts.join(r.word(&[".", ".", ".", "\u{3002}", "%2e"]));
    match r.draw(12) {
        0 => h.push('.'),
        1 => h.push_str(".1"),
        2 => h = format!("{}.{}", r.draw(300), h),
        _ => {}
    }
    h
}
fn main() {
    let mut r = Seed(1241);
    let mut frames = Results::default();
    let mut errors = Results::default();
    let mut graphs = Results::default();
    let (mut urls, mut policies, mut messages, mut manifests, mut hooks) = (
        Results::default(),
        Results::default(),
        Results::default(),
        Results::default(),
        Results::default(),
    );
    let doc = json!({"g":{"x":"U32","str":{"str":123},"b":"Bool","opt":{"option":"U64"},"rows":{"seq":"I32"},"bad":null,"object":{"record":{}},"empty":{"record":[]},"":{"record":[["x","F64"]]},"nested":{"array":[3,{"seq":"I16"}]},"wide":"I64"}});
    let plan = program(&doc);
    let canonical = doc.to_string();
    let types: Vec<u32> = plan
        .types
        .iter()
        .flat_map(|row| {
            [
                row.kind as u32,
                row.elem.map_or(u32::MAX, |e| e.0),
                row.fields.start,
                row.fields.len,
                0,
            ]
        })
        .collect();
    let fields: Vec<_> = plan.fields.iter().map(|f| f.ty.0).collect();
    let mut names = String::new();
    let ends: Vec<u32> = plan
        .fields
        .iter()
        .map(|f| {
            names.push_str(plan.str(f.name));
            names.len() as u32
        })
        .collect();
    let anchor = "addEventListener('pagehide',event=>{if(event.persisted)return;hidden=true;";
    let mut dst = vec![0; 32768];
    let mut why = vec![0; 32768];
    let mut scratch = vec![0; 32768];
    let mut tape = vec![0; 32768];
    let mut limits = vec![0; 32768];
    for i in 0..1_000_000 {
        let control = char::from(i as u8);
        let host = r.word(&[
            "localhost",
            "localhost",
            "127.1",
            "0x7f.0.1",
            "0177.1",
            "1.2.3.4",
            "a.test",
            "a..t",
            "a.",
            "%61.t",
            "xn--",
            "xn--bcher-kva",
            "bücher.test",
            "東京.example",
            "مثال.example",
            "हिन्दी.example",
            "aا.example",
            "िह.example",
            "a。b",
            "b%C3%BCcher",
            "[::1]",
            "a%2ft",
            "A_B",
            "user@a",
            "@a",
            ":@a",
            "exa\tmple",
            "a",
            "faß.de",
            "e\u{301}.x",
            "xn--a",
            "😀.test",
        ]);
        let prefix = r.word(&[
            "https://",
            "http://",
            "HTTPS:",
            " https:\\\\",
            "https://",
            "http:",
            "ftp://",
            "https://",
        ]);
        let suffix = r.word(&[
            "", ":443", ":080", ":65536", ":65535", ":0", "/foo?x#y", "?", "\\x", ":", "/:@",
        ]);
        let source = match r.draw(8) {
            0 => format!("{prefix}{control}{host}{suffix}"),
            1 => format!("{prefix}{host}:{}", r.draw(70000)),
            2 => format!("{prefix}{}.{}{suffix}", r.draw(1000000), host),
            3 => format!("{prefix}{host}{suffix}/{}", r.draw(100000000)),
            _ => format!("{prefix}{host}{suffix}"),
        };
        let node = frame::NodesRow {
            handlers: match i % 7 {
                0 => vec![0],
                1 => vec![1],
                2 => vec![0, 1],
                3 => vec![i as u8],
                _ => vec![],
            },
        };
        let policy = match (i / 7) % 8 {
            0 => None,
            1 => Some("allow-forms"),
            2 => Some("allow-same-origin"),
            3 => Some("allow-scripts"),
            4 => Some("allow-scripts\nallow-same-origin"),
            5 => Some("invalid"),
            _ => Some(""),
        };
        let p = frame::Plan {
            partition: i % 23 == 0,
            kind: match i % 13 {
                0 => 0,
                1 => 1,
                _ => 2,
            },
            src: &source,
            sandbox: policy,
        };
        frame::trial(&p, &node, i % 17 != 0, i % 2 == 0, &mut frames);
        let expected = url_origin(&source);
        let got = k::web_preview_origin(source.as_bytes(), &mut dst).unwrap();
        let actual = (got >= 0).then(|| String::from_utf8(dst[..got as usize].to_vec()).unwrap());
        let bad = expected.is_none();
        urls.compare(|| format!("{source:?}"), expected, actual, bad);
        let form = r.draw(3);
        let (policy, rows) = match form {
            0 => (json!({"origins":[]}), vec![]),
            1 => (json!({"origin":source}), vec![source.as_str()]),
            _ => (
                json!({"origins":["https://a",source]}),
                vec!["https://a", source.as_str()],
            ),
        };
        let data = rows.concat();
        let offsets: Vec<u32> = rows
            .iter()
            .scan(0, |n, s| {
                *n += s.len() as u32;
                Some(*n)
            })
            .collect();
        let expected = declared_origins(&policy).map(|_| ());
        let got=match k::web_preview_policy(if form==1 {1}else{2},data.as_bytes(),&offsets,&mut dst).unwrap(){
            0=>Ok(()),-5=>Err("Set exactly one of web_previews.origin or a nonempty web_previews.origins list."),
            -6=>Err("Each web_previews origin must be a canonical HTTPS or loopback HTTP origin without a path."),
            n=>panic!("policy {n}")
        };
        policies.compare(|| policy.to_string(), expected, got, expected.is_err());
        let surface = r.word(&[
            "\"g\"",
            "\"g\"",
            "\"g\"",
            "\"g\"",
            "  \"\\u0067\"\n",
            "\"\\uD800\"",
            "\"other\"",
            "null",
        ]);
        let topic = r.word(&[
            "x", "b", "str", "opt", "rows", "bad", "", "nested", "wide", "missing", "object", "empty",
        ]);
        let literal = match r.draw(12) {
            0 => format!("\"{topic}{control}\""),
            1 => format!("\n \"{topic}\" \r"),
            2 => "\"\\uDC00\"".to_owned(),
            _ => format!("\"{topic}\""),
        };
        let ty = match r.draw(6) {
            0 => r
                .word(&[
                    "-1",
                    "0x0",
                    "4294967296",
                    "4294967295",
                    "+0",
                    "00",
                    " 0",
                    "",
                ])
                .to_owned(),
            1 | 2 => match topic {
                "x" | "wide" => "0",
                "b" => "1",
                "opt" => "4",
                "str" => "2",
                "rows" => "5",
                "nested" => "13",
                "" => "14",
                "object" | "empty" => "12",
                _ => "3",
            }
            .to_owned(),
            _ => r.draw(20).to_string(),
        };
        let mut args = vec![
            surface.to_owned(),
            literal,
            format!("v{i}"),
            ty,
            "request".into(),
            "extra".into(),
        ];
        args.truncate(match r.draw(8) {
            0 => r.draw(7),
            1 => 6,
            2 => 5,
            _ => 4,
        });
        let arg = |j: usize| args.get(j).map_or(&[][..], |s| s.as_bytes());
        let expected = message::send(&plan, &args);
        let n = k::web_world_send(
            args.len() as u32,
            arg(0),
            arg(1),
            arg(2),
            arg(3),
            arg(4),
            canonical.as_bytes(),
            &types,
            &fields,
            names.as_bytes(),
            &ends,
            &mut scratch,
            &mut why,
            &mut dst,
        )
        .unwrap();
        let got = if n >= 0 {
            Ok(String::from_utf8(dst[..n as usize].to_vec()).unwrap())
        } else if n <= -10 {
            Err(String::from_utf8(why[..(-10 - n) as usize].to_vec()).unwrap())
        } else {
            Err(format!("abi {n}"))
        };
        let bad = expected.is_err();
        messages.compare(|| format!("{args:?}"), expected, got, bad);
        let enabled = r.draw(4) != 0;
        let raw = format!(
            "{control}{}{}{}\n{i}{}",
            r.word(&["", "a", "</script>"]),
            anchor.repeat(r.draw(3)),
            r.word(&["", "{", "}"]),
            control
        );
        let expected = original::attach(enabled, raw.clone());
        let n = k::web_world_wire(enabled.into(), raw.as_bytes(), &mut dst).unwrap();
        let got = if n >= 0 {
            Ok(String::from_utf8(dst[..n as usize].to_vec()).unwrap())
        } else {
            assert_eq!(n, -5);
            let m = k::web_world_wire_error(&mut dst).unwrap();
            Err(String::from_utf8(dst[..m as usize].to_vec()).unwrap())
        };
        let bad = expected.is_err();
        hooks.compare(|| format!("{raw:?}"), expected, got, bad);
        let files = r.word(&[
            r#"["embed.mjs"]"#,
            r#"["embed.mjs","a"]"#,
            r#"["\u0065mbed.mjs"]"#,
            r#"["a","embed.mjs","a"]"#,
            "null",
            "[]",
            "[0]",
            "[\"a\"]",
        ]);
        let topics = r.word(&[
            r#"{"a":"U8"}"#,
            r#"{"z":1,"a":[null,"x"]}"#,
            "{}",
            r#"{"a":1,"a":2}"#,
            "false",
            "[]",
            "null",
        ]);
        let depth = if i % 1024 == 0 {
            128 + r.draw(128)
        } else {
            r.draw(5)
        };
        let noise = format!("{}{}{}", "[".repeat(depth), i, "]".repeat(depth));
        let mut raw = format!(
            "{{\"noise\":{noise},\n\"files\":{files},\"messagesIn\":{topics}{}}}",
            r.word(&["", "", "", ",\"files\":[]", ",\"z\":null"])
        )
        .into_bytes();
        if i % 17 == 0 {
            let j = r.draw(raw.len());
            raw[j] = i as u8;
        }
        let decoded = serde_json::from_slice::<Bridge>(&raw);
        let diagnostic = match &decoded {
            Err(e) => Some(format!("game/bridge.json: {e}")),
            Ok(b) if !b.files.iter().any(|s| s == "embed.mjs") => {
                Some("bridge.json must list embed.mjs".to_owned())
            }
            _ => None,
        };
        let expected = decoded
            .ok()
            .filter(|b| b.files.iter().any(|s| s == "embed.mjs"))
            .map(|b| (b.files, serde_json::to_string(&b.messages).unwrap()));
        let mut meta = [0; 2];
        let n = k::web_world_bridge(&raw, &mut tape, &mut limits, &mut meta, &mut dst, &mut why)
            .unwrap();
        let got = (n >= 0).then(|| {
            let mut at = 0;
            let fs = limits[..n as usize]
                .iter()
                .map(|&end| {
                    let name = String::from_utf8(dst[at..end as usize].to_vec()).unwrap();
                    at = end as usize;
                    name
                })
                .collect();
            (
                fs,
                String::from_utf8(why[..meta[1] as usize].to_vec()).unwrap(),
            )
        });
        let bad = expected.is_none();
        let actual = (n < 0).then(|| bridge_error("game", &raw, n, &mut dst));
        errors.compare(
            || String::from_utf8_lossy(&raw).into_owned(),
            diagnostic,
            actual,
            bad,
        );
        manifests.compare(|| format!("{raw:?}"), expected, got, bad);
        let base = if i % 7 == 0 {
            json!(null)
        } else {
            json!({format!("dep{i}"):{},"a":{},"z":{}})
        };
        let output = match i % 8 {
            0 => json!({}),
            1 => json!(null),
            2 => json!({"a":{},"b":{}}),
            3 => json!({"i":{"exports":{}}}),
            4 => json!({"o":{"exports":[]}}),
            _ => json!({"index.mjs":{"exports":["implementation",format!("op{control}"),null,i]}}),
        };
        let raw = serde_json::to_vec(&json!({"outputs":output,"inputs":base})).unwrap();
        let value: Value = serde_json::from_slice(&raw).unwrap();
        let expected = value["inputs"].as_object().map(|inputs| {
            let mut words: Vec<_> = inputs.keys().cloned().collect();
            let length = words.len();
            let error = match value["outputs"].as_object() {
                None => 1,
                Some(o) if o.len() != 1 => 2,
                Some(o) => match o.values().next().unwrap()["exports"].as_array() {
                    None => 3,
                    Some(exports) => {
                        words.extend(exports.iter().filter_map(Value::as_str).map(str::to_owned));
                        0
                    }
                },
            };
            (length, error, words)
        });
        let mut meta = [0; 3];
        let n = k::web_modules_graph(
            &raw,
            &mut tape,
            &mut scratch,
            &mut dst,
            &mut limits,
            &mut meta,
        )
        .unwrap();
        assert!(n >= 0 || n == -5);
        let got = (n >= 0).then(|| {
            let mut at = 0;
            let words = limits[..n as usize]
                .iter()
                .map(|&end| {
                    let item = String::from_utf8(dst[at..end as usize].to_vec()).unwrap();
                    at = end as usize;
                    item
                })
                .collect();
            (meta[0] as usize, meta[2], words)
        });
        let bad = expected.as_ref().is_none_or(|(_, status, _)| *status != 0);
        graphs.compare(|| format!("{value}"), expected, got, bad);
    }
    let mut hosts = Results::default();
    for i in 0..1_000_000 {
        let _ = i;
        let source = format!(
            "{}{}{}{}",
            r.word(&["https://", "https://", "http://", "https:", "HTTP://", "https:\\\\"]),
            r.word(&["", "", "", "", "", "", "", "", "@", ":@", "u@", ":p@", "u:@", "@@", "%40@"]),
            host(&mut r),
            r.word(&["", "", "", ":443", ":80", ":8080", "/p?q#f", ":x", "#", "/\u{e9}"]),
        );
        let expected = url_origin(&source);
        let got = k::web_preview_origin(source.as_bytes(), &mut dst).unwrap();
        let actual = (got >= 0).then(|| String::from_utf8(dst[..got as usize].to_vec()).unwrap());
        let bad = expected.is_none();
        hosts.compare(|| format!("{source:?}"), expected, actual, bad);
    }
    hosts.report("web_preview_origin (composed UTS 46 hosts)");
    frames.report("web_preview_admit");
    errors.report("web_world_bridge (adapter diagnostic)");
    graphs.report("web_modules_graph");
    urls.report("web_preview_origin");
    policies.report("web_preview_policy");
    messages.report("web_world_send");
    hooks.report("web_world_wire");
    manifests.report("web_world_bridge (values and refusal class)");
}
