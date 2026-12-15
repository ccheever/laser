mod index_wire {
    include!("index_input.rs");
}

#[derive(Default)]
struct Store {
    entries: BTreeMap<String, Vec<Attr>>,
    writes: Vec<(String, Option<u32>)>,
}
impl Store {
    fn insert(&mut self, key: String, values: Vec<Attr>) -> Option<Vec<Attr>> {
        self.writes.push((key.clone(), Some(values[0].span.line)));
        self.entries.insert(key, values)
    }
    fn remove(&mut self, key: &String) -> Option<Vec<Attr>> {
        self.writes.push((key.clone(), None));
        self.entries.remove(key)
    }
    fn len(&self) -> usize {
        self.entries.len()
    }
}

fn index_sample(pattern: &str, prior: &[&str], capture: bool) {
    use contract_syntax::Param;
    let mut file = File::default();
    let mut cx = Lowerer {
        sites: Some(Capture {
            capture_omissions: capture,
        }),
        ..Default::default()
    };
    for &name in prior {
        cx.styles.entries.insert(name.to_string(), vec![]);
        cx.omitted_styles.entries.insert(name.to_string(), vec![]);
    }
    for (i, c) in pattern.chars().enumerate() {
        let span = Span::point(10 + i as u32, 2);
        let mut attrs = vec![];
        for name in ["width", "color"].into_iter().take(1 + i % 2) {
            attrs.push(Attr {
                name: name.into(),
                value: Expr::Str("x".into(), span),
                span,
                written: true,
            });
        }
        let params = if c.is_lowercase() {
            vec![Param {
                name: "arg".into(),
                span,
                ty: None,
            }]
        } else {
            vec![]
        };
        file.styles.push(StyleDecl {
            name: c.to_uppercase().collect(),
            params,
            attrs,
            base: None,
            reduced_motion: vec![],
            span,
        });
    }
    let (keys, decls) = index_wire::encode(cx.styles.entries.keys(), &file.styles);
    let mut input = vec![u8::try_from(keys.len()).unwrap()];
    input.extend(keys);
    input.extend(decls);
    cx.declare_styles(&file);
    assert_eq!(cx.styles.writes.len(), cx.omitted_styles.writes.len());
    let mut expected = vec![];
    let mut errors = cx.errors.iter().peekable();
    for ((name, line), (other, omitted)) in cx.styles.writes.iter().zip(&cx.omitted_styles.writes) {
        let index = (line.unwrap() - 10) as usize;
        assert_eq!(name, other);
        assert_eq!(*name, file.styles[index].name);
        let message = if let Some(error) = errors.next_if(|e| e.span == file.styles[index].span) {
            format!("{}\0{}", error.id, error.message)
        } else {
            String::new()
        };
        // The partition service keeps the first row and optionally
        // returns the rest as the omissions for this publication.
        let count = if capture {
            file.styles[index].attrs.len() - 1
        } else {
            0
        };
        expected.extend([
            index as u8,
            count as u8,
            1 + omitted.is_some() as u8,
            message.len() as u8,
        ]);
        expected.extend(message.as_bytes());
    }
    assert!(errors.next().is_none());
    emit(
        "class_index",
        "",
        &input,
        cx.styles.writes.len() as u64,
        &expected,
    );

    // Project the pinned implementation's actual table writes and final
    // values independently of the declaration plan and diagnostic bytes.
    fn event(bytes: &mut Vec<u8>, name: &str, line: Option<u32>, omitted: bool) {
        bytes.push(u8::try_from(name.len()).unwrap());
        bytes.extend(name.as_bytes());
        bytes.push(u8::try_from(line.unwrap_or_default()).unwrap());
        bytes.push(1 + u8::from(omitted));
    }
    let mut writes = Vec::new();
    for &name in prior {
        event(&mut writes, name, None, true);
    }
    for ((name, line), (_, omitted)) in cx.styles.writes.iter().zip(&cx.omitted_styles.writes) {
        event(&mut writes, name, *line, omitted.is_some());
    }
    let mut final_rows = Vec::new();
    for (name, attrs) in &cx.styles.entries {
        let line = attrs.first().map(|a| a.span.line);
        let omitted = cx.omitted_styles.entries.contains_key(name);
        event(&mut final_rows, name, line, omitted);
    }
    emit("class_store", "", &writes, cx.omitted_styles.len() as u64, &final_rows);

}

pub fn indices() {
    for pattern in [
        "",
        "A",
        "a",
        "aA",
        "Aa",
        "AA",
        "ABABA",
        "aAbbA",
        "AaAABb",
        "BABCbA",
        "éÉAÉB",
        "BAAÉabBA",
        "ABCDEFGHABAA",
        "AbcDEfGhFca",
    ] {
        for prior in [&[][..], &["B"], &["A", "É"], &["OTHER", "A", "C"]] {
            for capture in [true, false] {
                index_sample(pattern, prior, capture);
            }
        }
    }
}
