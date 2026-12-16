fn member_case(index: usize, id: u32, subject: &str, record: Option<&mut Vec<serde_json::Value>>) {
    let kind = (index % 3) as u32;
    let flags = ((index / 3) % 32) as u32;
    let region = [
        exact_plan::RegionKind::When,
        exact_plan::RegionKind::Match,
        exact_plan::RegionKind::Each,
    ][kind as usize];
    let x = (flags & 2 != 0).then(|| "x3".to_owned());
    let arms = [
        (flags & 8 != 0).then(|| "[a,b]".to_owned()),
        (flags & 16 != 0).then(|| "[c]".to_owned()),
    ];
    let value = member_reference(
        region,
        id,
        flags & 1 != 0,
        flags & 2 != 0,
        flags & 4 != 0,
        subject.to_owned(),
        "v3".into(),
        x.clone(),
        "f(v3)".into(),
        &arms,
    );
    let args = [
        subject,
        "v3",
        x.as_deref().unwrap_or_default(),
        "f(v3)",
        arms[0].as_deref().unwrap_or_default(),
        arms[1].as_deref().unwrap_or_default(),
    ];
    let [s, v, x, key, a, b] = args.map(str::as_bytes);
    let mut dst = vec![0; value.len()];
    let n = crate::web_k::web_bindings_member_region(kind, flags, id, s, v, x, key, a, b, &mut dst)
        .unwrap();
    assert_eq!(
        n,
        value.len() as i64,
        "{kind} {flags}: {}",
        String::from_utf8_lossy(&dst)
    );
    assert_eq!(std::str::from_utf8(&dst).unwrap(), value, "{kind} {flags}");
    if let Some(out) = record {
        out.push(serde_json::json!([25, kind, args, flags, value, id]));
    }
}

// Same entry-and-extend operation as members::tree, with provider runs
// supplied directly. Compare the name spans and every Code payload.
fn arm_case(names: &[&str], bits: u64, record: Option<&mut Vec<serde_json::Value>>) {
    let mut text = String::new();
    let mut spans = Vec::new();
    let mut words = Vec::new();
    let mut map = BTreeMap::<String, Vec<Code>>::new();
    for (i, guard) in names.iter().enumerate() {
        text.push_str(guard);
        let mut run = Vec::new();
        for j in 0..1 + ((bits >> (i % 64)) & 1) {
            let offset = bits.rotate_left(i as u32) as u32;
            let len = (j + 1) as u32;
            words.extend([offset, len]);
            run.push(Code { offset, len });
        }
        spans.extend([text.len() as u32, words.len() as u32]);
        map.entry(guard.to_string()).or_default().extend(run);
    }
    let mut expected = Vec::new();
    for (name, codes) in map {
        let i = names.iter().position(|s| *s == name).unwrap();
        let end = spans[i * 2];
        expected.extend([end - name.len() as u32, end, codes.len() as u32 * 2]);
        expected.extend(codes.iter().flat_map(|code| [code.offset, code.len]));
    }
    let mut dst = vec![0; expected.len()];
    let n = crate::web_k::web_bindings_arms(text.as_bytes(), &spans, &words, &mut dst).unwrap();
    assert_eq!(n, expected.len() as i64);
    assert_eq!(dst, expected);
    if let Some(out) = record {
        out.push(serde_json::json!([
            26,
            0,
            text.as_bytes(),
            spans,
            expected,
            words
        ]));
    }
}
