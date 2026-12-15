fn lo_index_log(units: &Units, keys: &[LoKey<'_>], paths: &Paths<'_>) {
    use std::io::Write;
    let Some(path) = std::env::var_os("LOOP_INDEX_OBSERVATIONS") else {
        return;
    };
    let (words, text) = lo_index_pack(units, keys);
    let mut expected = vec![
        paths.prefixes.len() as u64,
        paths.names.len() as u64,
        paths.visits,
    ];
    for &(name, owner, declared, included) in &paths.trace {
        let source = keys.iter().position(|k| k.0 == name).unwrap();
        let range = &paths.prefixes[name];
        let index = owner.map_or(0, |p| keys.iter().position(|k| k.1 == Some(p)).unwrap() + 1);
        let mut flags = declared as u64;
        if owner.is_some_and(|p| units.inputs.contains_key(p)) {
            flags |= 4;
        }
        let mut end = 0;
        if included {
            flags |= 8;
            assert_eq!(paths.names[range.start], name);
            if let Some(p) = owner {
                end = paths.owners[p]
                    .iter()
                    .find(|r| r.start == range.start)
                    .map_or(0, |r| r.end);
            }
        }
        expected.extend([
            source as u64,
            range.start as u64,
            range.end as u64,
            index as u64,
            flags,
            end as u64,
        ]);
    }
    let line = serde_json::to_string(&(words, text, expected)).unwrap();
    let mut out = std::fs::OpenOptions::new()
        .append(true)
        .create(true)
        .open(path)
        .unwrap();
    writeln!(out, "{line}").unwrap();
}

#[test]
fn lo_index_cases() {
    let mut units = lo_empty();
    units.inputs.insert("pkg".into(), Default::default());
    let keys = [("z", Some("pkg")), ("Cargo.toml", None)];
    lo_index_log(&units, &keys, &lo_index_reference(&units, &keys));
    let mut seed = 0xda242591002;
    for n in 0..=50 {
        for _ in 0..5 {
            let (units, keys) = lo_index_sample(&mut seed, n);
            lo_index_log(&units, &keys, &lo_index_reference(&units, &keys));
        }
    }
}
