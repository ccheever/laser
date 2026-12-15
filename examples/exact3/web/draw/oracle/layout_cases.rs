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
        vec![List(Box::new(Record(vec![
            ("a".into(), Bool),
            ("b".into(), String),
        ])))],
        vec![Enum(vec!["A".into(), "B".into()])],
        vec![Enum(vec!["A".into()])],
        vec![Number, Bool],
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
    let legacy = br#"{"version":2,"args":[{"List":[{"Scalar":"Number"},1]}]}"#;
    let id = signature_id(legacy);
    let known = Layout::read(&[List(Box::new(Number))]).unwrap();
    known.verify(legacy, id).unwrap();
    println!("diff\t1\t0600\t{}\t{id}\t", crate::hex(legacy));
}

pub fn number() -> (Layout, Vec<u8>, u32) {
    let layout = Layout::read(&[SurfaceType::Number]).unwrap();
    let id = layout.id();
    let sig = layout.descriptor().into_bytes();
    (layout, sig, id)
}
