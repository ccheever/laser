// Inputs include each IEEE class in every operand slot. Rust's match
// expressions and did_you_mean are harvested from the pinned driver.
include!("predicate.rs");

fn number(seed: &mut u64, i: usize) -> f64 {
    *seed = seed
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    match i % 64 {
        0 => -0.0,
        1 => 0.0,
        2 => f64::INFINITY,
        3 => f64::NEG_INFINITY,
        4 => f64::from_bits(0x7ff8000000000042),
        5 => f64::from_bits(1),
        6 => -f64::from_bits(1),
        7 => f64::MAX,
        8 => f64::MIN_POSITIVE,
        _ => f64::from_bits(*seed),
    }
}

fn generated(i: usize, seed: &mut u64) {
    let [a, b, e, w] = [0, 7, 21, 35].map(|j| number(seed, i + j));
    let pair = i % 3 != 0;
    let count = if i % 7 == 0 {
        (i % 4) as u32
    } else {
        1 + u32::from(pair)
    };
    let op = (i % 4) as u32;
    let expected = reference(pair, count, op, a, b, e, w).unwrap_or_else(|s| match s.as_str() {
        "the session returned an incomplete layout measurement" => 2,
        "layout requires a numeric comparison" => 3,
        _ => panic!("{s}"),
    });
    let input = [a, b, e, w].map(f64::to_bits);
    assert_eq!(
        k::ses_driver_layout(pair, count, op, a, b, e, w).unwrap(),
        expected,
        "layout {i} {input:x?}"
    );
    let measured = k::ses_driver_measured(pair, a, b).unwrap();
    let raw = if pair { a - b } else { a };
    assert!(
        (raw.is_nan() && measured.is_nan()) || raw.to_bits() == measured.to_bits(),
        "measure {i} {input:x?}"
    );
    let mut out = [0; 350];
    let n = k::ses_driver_number(a, &mut out).unwrap();
    assert_eq!(
        &out[..n as usize],
        a.to_string().as_bytes(),
        "render {i} {input:x?}"
    );

    let kinds = [
        "a", "A", "Z", "é", "🙂", "日", "\t", "\n", "\0", "-", "ß", "\u{300}", " ",
    ];
    let mut word = |n: usize| -> String {
        (0..n)
            .map(|_| {
                *seed = seed
                    .wrapping_mul(2862933555777941757)
                    .wrapping_add(3037000493);
                kinds[(*seed >> 32) as usize % kinds.len()]
            })
            .collect()
    };
    let target = word(i % 8);
    let mut words = vec![word(i % 6), word((i / 5) % 6)];
    match i % 5 {
        0 => words.push(target.to_ascii_uppercase()),
        1 => words.push(target.clone()),
        2 => words.push(words[0].clone()),
        3 => words.clear(),
        _ => {}
    }
    let mut sorted = words.clone();
    sorted.sort();
    sorted.dedup();
    let want = did_you_mean(&target, &sorted);
    let paged = ranked(&target, words.iter().map(String::as_str))
        .map_or_else(String::new, |id| format!(" (did you mean {id:?}?)"));
    assert_eq!(paged, want, "paged hint {i} {target:?} {words:?}");
    let mut names = k::SesDriverNames::default();
    assert!(k::ses_driver_load(&mut names).unwrap());
    let mut data = [0; 128];
    let mut ends = [0; 3];
    for s in &words {
        assert!(k::ses_driver_add(&mut names, s.as_bytes(), &mut data, &mut ends).unwrap());
    }
    let hint = k::ses_driver_suggest(names, target.as_bytes(), &data, &ends, &mut out).unwrap();
    let shown = if hint == -3 {
        String::new()
    } else {
        let found = std::str::from_utf8(&out[..hint as usize]).unwrap();
        format!(" (did you mean {found:?}?)")
    };
    assert_eq!(shown, want, "hint {i} {target:?} {words:?}");
    let words_end = &ends[..words.len()];
    let raw = &data[..names.used as usize];
    let found = words.contains(&target);
    assert_eq!(
        k::ses_driver_declared(target.as_bytes(), raw, words_end).unwrap(),
        found,
        "names {i} {words:?} {target:?}"
    );
    let n = k::ses_driver_join(raw, words_end, b", ", b"", target.as_bytes(), &mut out).unwrap();
    let result = words.join(", ") + &target;
    assert_eq!(
        &out[..n as usize],
        result.as_bytes(),
        "join {i} {words:?} {target:?}"
    );
    assert_eq!(
        k::ses_driver_equal(target.as_bytes(), raw).unwrap(),
        target.as_bytes() == raw,
        "equal {i}"
    );
    let tag = (i % 47) as u32;
    let error = match i % 3 {
        0 => format!("{target}found no control"),
        1 => format!("found no field{target}"),
        _ => target.clone(),
    };
    assert_eq!(
        k::ses_driver_hintable(tag, error.as_bytes()).unwrap(),
        matches!(tag, 0 | 16)
            && (error.contains("found no control") || error.contains("found no field")),
        "error {i} {error:?}"
    );
    // Exercise the same row projection as the live adapter, using
    // independently formatted Rust diagnostics and join sequences.
    let mut formatted = String::new();
    emit(&mut formatted, 8, &[&target]);
    assert_eq!(
        formatted,
        format!("expected tree to have {target}"),
        "field {i}"
    );
    formatted.clear();
    for (j, name) in words.iter().enumerate() {
        emit(
            &mut formatted,
            if j == 0 { 41 } else { 42 },
            &[", ", "", name],
        );
    }
    emit(&mut formatted, 43, &[&target]);
    assert_eq!(formatted, result, "fragments {i}");
    let mut calls = words;
    if i % 2 == 0 {
        calls.push("outstanding".into())
    }
    let mut states = String::new();
    let ends: Vec<_> = calls
        .iter()
        .map(|s| {
            states.push_str(s);
            states.len() as u32
        })
        .collect();
    let want = calls
        .iter()
        .position(|s| s == "outstanding")
        .map_or(0, |j| (30000u64 << 32) | (j as u64 + 1));
    assert_eq!(
        k::ses_settle(states.as_bytes(), &ends).unwrap(),
        want,
        "wait {i} {calls:?}"
    );
}
