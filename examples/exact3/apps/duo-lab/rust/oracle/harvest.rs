// Compiled in the private tests module of a scratch copy. No edits to the oracle.
#[test]
fn harvest() {
    use std::io::Write;
    let mut out = std::fs::File::create("answers").unwrap();
    let mut seed = 67231u32;
    for (name, _, _) in REFERENCE {
        let sizes: &[usize] = match name {
            "items" => &[3, 24],
            "document" => &[1, 14],
            "feed" => &[25, 200],
            "keyboardRows" => &[5, 39, 40],
            _ => &[],
        };
        let mut inputs = vec![None];
        inputs.extend(sizes.iter().copied().map(Some));
        if let Some(&max) = sizes.last() {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            inputs.extend([Some(0), Some(seed as usize % max)]);
        }
        for size in inputs {
            let counter = Rc::new(Cell::new(0));
            let mut d = DuoData {
                size,
                draws: Some(counter.clone()),
                repeat_feed: false,
            };
            let v = d.query(name, &[]).unwrap();
            writeln!(
                out,
                "{} {} {} {} {}",
                name,
                size.unwrap_or(u32::MAX as usize),
                MULTIPLIER,
                counter.get(),
                hex(v)
            )
            .unwrap();
        }
        assert!(
            matches!(DuoData.query(name,&[Value::Bool(false)]),Err(DataError::BadArguments(s)) if s=="expected no arguments")
        );
        writeln!(out, "{name} -3").unwrap();
    }
    for name in ["feeds", "✨", ""] {
        assert!(matches!(DuoData.query(name,&[]),Err(DataError::UnknownSource(s)) if s==name));
        writeln!(out, "{name} -2").unwrap();
    }
    let draws = Rc::new(Cell::new(0));
    let v = answer(&[], &[&["id", "title", "summary", "body"]], || {
        items(
            &mut Lcg::<{ MULTIPLIER + 1 }> {
                state: 1076,
                draws: draws.clone(),
            },
            &TITLES,
        )
    })
    .unwrap();
    writeln!(
        out,
        "items 24 {} {} {}",
        MULTIPLIER + 1,
        draws.get(),
        hex(v)
    )
    .unwrap();
    let mut d = DuoData {
        repeat_feed: true,
        ..Default::default()
    };
    assert!(query_draws(&mut d, "feed", 200, 55).is_err());
    writeln!(out, "repeat {}", d.draws.unwrap().get()).unwrap();
}
fn hex(v: Value) -> String {
    use std::fmt::Write;
    v.to_bytes().iter().fold(String::new(), |mut s, b| {
        write!(s, "{b:02x}").unwrap();
        s
    })
}
