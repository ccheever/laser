    // This fixture has fully mapped literal arms. Reject any extra work
    // instead of silently invoking the original Rust visitor.
    fn encode(
        value: &Entry,
        map: &mut impl FnMut(&Value) -> Checked<String>,
        names: &mut String, spans: &mut Vec<u32>,
        words: &mut Vec<u32>,
        text: &mut String,
    ) -> Checked<u32> {
        let (key, yes, no, js) = if let Some((c, a, b)) = value.choice.as_deref() {
            assert!(c.taken.is_none(), "unexpected preselected arm");
            let yes = encode(a, map, names, spans, words, text)?;
            let no = encode(b, map, names, spans, words, text)?;
            spans.extend([u32::try_from(names.len()).unwrap(),c.key().len().try_into().unwrap()]);
            names.push_str(c.key());
            (0, yes, no, c.js.clone())
        } else {
            spans.extend([u32::MAX,0]);
            (0, 0, 0, map(value.value.as_ref().expect("expected finite literal"))?)
        };
        let root = u32::try_from(words.len()/6).unwrap();
        words.extend([key, 0, yes, no, text.len().try_into().unwrap(), js.len().try_into().unwrap()]);
        text.push_str(&js);
        Ok(root)
    }

    let mut words = Vec::new();
    let mut text = String::new();
    let mut names=String::new();
    let mut spans=Vec::new();
    let root=encode(&value,map,&mut names,&mut spans,&mut words,&mut text)?;
    let dimension=scope.string_choices;
    let js=mapped(&mut words,root,dimension,&text,&names,&spans);
    record_fixture(&words,root,dimension,&text,&js);
    Ok((js,traps))
}
