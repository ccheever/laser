    // This fixture has fully mapped literal arms. Reject any extra work
    // instead of silently invoking the original Rust visitor.
    fn encode(
        value: &Entry,
        map: &mut impl FnMut(&Value) -> Checked<String>,
        keys: &mut BTreeMap<String, u32>,
        words: &mut Vec<u32>,
        text: &mut String,
    ) -> Checked<u32> {
        let (key, yes, no, js) = if let Some((c, a, b)) = value.choice.as_deref() {
            assert!(c.taken.is_none(), "unexpected preselected arm");
            let next = u32::try_from(keys.len() + 1).unwrap();
            let key = *keys.entry(c.key().to_owned()).or_insert(next);
            let yes = encode(a, map, keys, words, text)?;
            let no = encode(b, map, keys, words, text)?;
            (key, yes, no, c.js.clone())
        } else {
            (0, 0, 0, map(value.value.as_ref().expect("expected finite literal"))?)
        };
        let root = u32::try_from(words.len()/6).unwrap();
        words.extend([key, 0, yes, no, text.len().try_into().unwrap(), js.len().try_into().unwrap()]);
        text.push_str(&js);
        Ok(root)
    }

    let mut words = Vec::new();
    let mut text = String::new();
    let root = encode(&value, map, &mut BTreeMap::new(), &mut words, &mut text)?;
    let dimension = scope.string_choices;
    let mut dst = vec![0; 32];
    loop {
        let n = lower_abi::web_lower_finite_lower(&words, root, dimension, text.as_bytes(), &mut dst).unwrap();
        if n == -1 {
            dst.resize(dst.len()*2, 0);
            continue;
        }
        dst.truncate(usize::try_from(n).unwrap());
        let js = String::from_utf8(dst).unwrap();
        use std::io::Write;
        let record = serde_json::json!([words, root, dimension, text, js]);
        let mut log = std::fs::OpenOptions::new().create(true).append(true)
            .open(std::env::var_os("WEB_FINITE_ROWS").unwrap()).unwrap();
        log.write_all(format!("{record}\n").as_bytes()).unwrap();
        return Ok((js, traps));
    }
}
