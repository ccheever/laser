// Compiled in the private module of the unchanged source copy.
pub fn vectors(entry: &Path) {
    use SurfaceType::*;
    let (plan, map) = contract::compile_path_mapped_with_omissions(entry, false).unwrap();
    let mut cases = vec![
        map.surface_signature(SurfacesId(0)).unwrap().to_vec(),
        vec![],
        vec![Number],
        vec![Bool],
        vec![String],
        vec![List(Box::new(Number))],
        vec![Record(vec![("drawingFieldMetadataCanary".into(), Number)])],
        vec![List(Box::new(Record(vec![
            ("stop-id".into(), String),
            ("type".into(), Number),
        ])))],
        vec![
            Enum(vec!["é".into(), "a\"\\\n".into()]),
            List(Box::new(Bool)),
            Record(vec![("value".into(), Bool), ("foo".into(), String)]),
        ],
        vec![List(Box::new(Record(vec![
            ("stop-id".into(), String),
            ("stop_id".into(), Number),
        ])))],
        vec![Record(vec![])],
        vec![Record(vec![("a".into(), List(Box::new(Number)))])],
        vec![Record(vec![("a".into(), Record(vec![]))])],
        vec![List(Box::new(List(Box::new(Number))))],
    ];
    for name in ["self", "Self", "super", "crate", "_", "-"] {
        cases.push(vec![List(Box::new(Record(vec![(name.into(), Bool)])))]);
    }
    for ty in [Unknown, Unit, Action, Option, NestedList, NestedRecord] {
        cases.push(vec![Number, ty.clone()]);
        cases.push(vec![List(Box::new(ty.clone()))]);
        for list in [false, true] {
            let item = Record(vec![("left".into(), ty.clone())]);
            cases.push(vec![if list { List(Box::new(item)) } else { item }]);
        }
    }
    let mut seed = 1234567u32;
    for i in 0..10 {
        let mut args = Vec::new();
        for j in 0..i {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let mut item = [Number, Bool, String, Enum(vec![format!("word{j}")])]
                [(seed >> 30) as usize]
                .clone();
            if seed & 4 != 0 {
                item = Record(vec![(format!("f-{seed}"), item)]);
            }
            if seed & 8 != 0 {
                item = List(Box::new(item));
            }
            args.push(item);
        }
        cases.push(args);
    }
    for args in cases {
        let input = crate::hex(&crate::wire::wire(&args));
        match Layout::read(&args) {
            Err(e) => println!(
                "layout\t0\t{input}\t0\t5\t{}\t0\t0",
                crate::hex(e.as_bytes())
            ),
            Ok(v) => {
                let mut set = BTreeSet::new();
                v.writers(&mut set);
                let mask = set.iter().fold(0, |bits, k| bits | (1u32 << (*k as u32)));
                set.insert(Writer::Number);
                let js = v.javascript(&Writer::arguments(&set));
                for (op, text) in [v.descriptor(), v.rust(), js].into_iter().enumerate() {
                    println!(
                        "layout\t{op}\t{input}\t{}\t0\t{}\t{}\t{mask}",
                        mask | 1,
                        crate::hex(text.as_bytes()),
                        v.fixed_input_bytes()
                    );
                }
            }
        }
    }
}

pub fn differences() {
    use SurfaceType::*;
    for mask in 0..32u32 {
        let writers = [
            Writer::Number,
            Writer::Text,
            Writer::Boolean,
            Writer::List,
            Writer::Record,
        ]
        .into_iter()
        .filter(|w| mask & (1 << (*w as u32)) != 0)
        .collect();
        let mut js = std::string::String::new();
        Writer::emit(&mut js, &writers, &Writer::arguments(&writers));
        println!("pack\t{mask}\t\t\t0\t{}", crate::hex(js.as_bytes()));
    }
    let row = |name: &str, t| List(Box::new(Record(vec![(name.to_owned(), t)])));
    let cases = vec![
        vec![],
        vec![Bool],
        vec![Number],
        vec![List(Box::new(Number))],
        vec![row("a", Bool)],
        vec![row("b", Bool)],
        vec![row("a", Number)],
        vec![row("a", Enum(vec!["A".into()]))],
        vec![row("a", Enum(vec!["B".into()]))],
        vec![List(Box::new(Record(vec![
            ("a".into(), Bool),
            ("b".into(), String),
        ])))],
        vec![Enum(vec!["A".into(), "B".into()])],
        vec![Enum(vec!["A".into()])],
        vec![Number, Bool],
        vec![Enum(vec![
            "'\\\0\n\t\r\u{301}\u{200d}\u{7f}é\"\u{10ffff}".into()
        ])],
    ];
    for (i, a) in cases.iter().enumerate() {
        let layout = Layout::read(a).unwrap();
        let left = crate::hex(&crate::wire::wire(a));
        for (j, b) in cases.iter().enumerate() {
            let other = Layout::read(b).unwrap();
            let diff = layout
                .difference(&other, "call", "first call")
                .unwrap_or_default();
            println!(
                "diff\t0\t{left}\t{}\t0\t{}",
                crate::hex(&crate::wire::wire(b)),
                crate::hex(diff.as_bytes())
            );
            if j == i || j == 4 || i == 4 {
                let sig = other.descriptor();
                let id = other.id();
                let err = layout.verify(sig.as_bytes(), id).err().unwrap_or_default();
                println!(
                    "diff\t1\t{left}\t{}\t{id}\t{}",
                    crate::hex(sig.as_bytes()),
                    crate::hex(err.as_bytes())
                );
            }
        }
        let sig = layout.descriptor();
        for other in [sig.clone(), sig.replace("\"version\":3", "\"version\":4")] {
            let err = layout.verify(other.as_bytes(), 1).unwrap_err();
            println!(
                "diff\t1\t{left}\t{}\t1\t{}",
                crate::hex(other.as_bytes()),
                crate::hex(err.as_bytes())
            );
        }
    }
    let (layout, _, id) = number();
    for raw in crate::module_cases::malformed() {
        let err = layout.verify(raw.as_bytes(), id).unwrap_err();
        println!(
            "diff\t1\t00\t{}\t{id}\t{}",
            crate::hex(raw.as_bytes()),
            crate::hex(err.as_bytes())
        );
    }
    let legacy = br#"{"version":2,"args":[{"List":[{"Scalar":"Number"},1]}]}"#;
    let id = signature_id(legacy);
    let known = Layout::read(&[List(Box::new(Number))]).unwrap();
    let ignored = format!(
        r#"{{"ignored":{}0{},"version":3,"args":[]}}"#,
        "[".repeat(256),
        "]".repeat(256)
    );
    for raw in [
        &ignored[..],
        r#""a""#,
        r#"{"args":"foo"}"#,
        r#"{"version":"\n\u0345"}"#,
        r#"{"version":3,"args":[{"Record":[["x"]]}]}"#,
        r#"{"version":3,"args":[{"Record":[[]]}]}"#,
        r#"{"version":3,"args":[{"List":false}]}"#,
        r#"{"version":3,"args":[{"List":{"List":{"Scalar":"Number"}}}]}"#,
        r#"{"version":3,"args":[{"List":[{"List":{"Scalar":"Number"}},null]}]}"#,
        r#"{"version":3,"args":[{"Record":[]}]}"#,
        r#"{"version":3,"args":[{"Record":[["self","Text"],["self","Number"]]}]}"#,
        "",
        "[",
        "{",
        "{ }",
        "{\n",
        "{x",
        "xxx",
        "null",
        "false",
        "1",
        "[]",
        "[2]",
        r#"{"version":3}"#,
        r#"{"args":[]}"#,
        r#"{"args":3}"#,
        r#"{"version":false}"#,
        r#"{"args":[{"Scalar":"X"}]}"#,
        r#"{"args":[{"X":1}]}"#,
        r#"{"version":1,"version":2}"#,
        r#"{"args":[],"args":[]}"#,
        r#"{"args":[],"version":3}x"#,
    ] {
        let err = known.verify(raw.as_bytes(), id).unwrap_err();
        println!(
            "diff\t1\t0600\t{}\t{id}\t{}",
            crate::hex(raw.as_bytes()),
            crate::hex(err.as_bytes())
        );
    }
    // Every JSON kind where the reader expects another, stray bytes after
    // an externally tagged enum and values cut off inside a list (sweep
    // survivors signature.lsrk:36, :100 and :239). Two cut-off lists where
    // the texts still differ are in repro/drawing_layout.lsrk.
    let kinds = ["null", "true", "1.5", "-1", "7", "\"x\"", "[]", "{}", "[1]", "{\"a\":1}"];
    let mut probes = Vec::new();
    for k in kinds {
        probes.push(format!(r#"{{"version":{k},"args":[]}}"#));
        probes.push(format!(r#"{{"version":3,"args":{k}}}"#));
        probes.push(format!(r#"{{"version":3,"args":[{k}]}}"#));
        probes.push(format!(r#"{{"version":3,"args":[{{"Scalar":{k}}}]}}"#));
        probes.push(format!(r#"{{"version":3,"args":[{{"Scalar":{{"Enum":{k}}}}}]}}"#));
        probes.push(format!(r#"{{"version":3,"args":[{{"Record":{k}}}]}}"#));
        probes.push(format!(r#"{{"version":3,"args":[{{"Record":[{k}]}}]}}"#));
        probes.push(format!(r#"{{"version":3,"args":[{{"Record":[[{k},"Number"]]}}]}}"#));
        probes.push(format!(r#"{{"version":3,"args":[{{"Record":[["a",{k}]]}}]}}"#));
        probes.push(format!(r#"{{"version":3,"args":[{{"List":{k}}}]}}"#));
        probes.push(format!(r#"{{"version":2,"args":[{{"List":[{{"Scalar":"Number"}},{k}]}}]}}"#));
        probes.push(k.to_string());
    }
    for tail in [
        r#"{"Scalar":"Number"x}"#,
        r#"{"Scalar":"Number","x":1}"#,
        r#"{"Scalar":{"Enum":["A"]}x}"#,
        r#"{"Record":[["a","Number"]]x}"#,
        r#"{"List":{"Scalar":"Number"}x}"#,
        r#"{"List":{"List":{"Scalar":"Number"}x}}"#,
        r#"{"List":{"Scalar":"Number"},"x":1}"#,
        r#"{"List":[{"Scalar":"Number"},1,2]}"#,
        r#"{"List":{"X":1}}"#,
        r#"{"List":[{"X":1}"#,
        r#"{"List":"#,
    ] {
        probes.push(format!(r#"{{"version":3,"args":[{tail}]}}"#));
    }
    // Sweep survivors signature.lsrk:54, :71 and :166: an ignored field
    // whose value is malformed (base_skip_field refuses, the reader reports),
    // an empty variant list, and non-object list items.
    for raw in [
        r#"{"version":3,"args":[],"x":[1,]}"#,
        r#"{"version":3,"args":[],"x":{"a":1,}}"#,
        r#"{"x":[{"a":[1,]}],"version":3,"args":[]}"#,
        r#"{"x":{"a":[{"b":2,}]},"version":3,"args":[]}"#,
        r#"{"x":[1 2],"version":3,"args":[]}"#,
        r#"{"version":3,"x":tru,"args":[]}"#,
        r#"{"x":{"a":},"version":3,"args":[]}"#,
        r#"{"x":"\u12","version":3,"args":[]}"#,
        r#"{"x":01,"version":3,"args":[]}"#,
        r#"{"x":[[[]]],"version":3,"args":[]}"#,
        r#"{"x":[1,2","version":3,"args":[]}"#,
        r#"{"version":3,"args":[{"Scalar":{"Enum":[]}}]}"#,
        r#"{"version":3,"args":[{"Record":[["a",{"Scalar":{"Enum":[]}}]]}]}"#,
        r#"{"version":3,"args":[1,{"Scalar":"Number"}]}"#,
        r#"{"version":3,"args":[{"Scalar":"Number"},[]]}"#,
        r#"{"version":3,"args":[{"Scalar":1}],"version":3}"#,
        // signature.lsrk:40 and :205: whitespace before a stray byte after
        // an enum, and bytes after the legacy array form.
        "{\"version\":3,\"args\":[{\"Scalar\":\"Number\" x}]}",
        "{\"version\":3,\"args\":[{\"Scalar\":\"Number\"\t\n\r x}]}",
        "{\"version\":3,\"args\":[{\"Scalar\":\"Number\"\n}]}",
        r#"[3,[]] x"#,
        r#"[3,[]]]"#,
        r#"[3,[{"Scalar":"Number"}]] 1"#,
        r#"[3,[],4]"#,
        r#"[3,[],{"a":1}]"#,
        r#"[3,[],]"#,
        r#"[3,[] 4]"#,
        r#"[3,[]]  "#,
    ] {
        probes.push(raw.to_string());
    }
    for raw in &probes {
        let err = known.verify(raw.as_bytes(), id).err().unwrap_or_default();
        println!(
            "diff\t1\t0600\t{}\t{id}\t{}",
            crate::hex(raw.as_bytes()),
            crate::hex(err.as_bytes())
        );
    }
    known.verify(legacy, id).unwrap();
    println!("diff\t1\t0600\t{}\t{id}\t", crate::hex(legacy));
}

pub fn number() -> (Layout, Vec<u8>, u32) {
    let layout = Layout::read(&[SurfaceType::Number]).unwrap();
    let id = layout.id();
    let sig = layout.descriptor().into_bytes();
    (layout, sig, id)
}
