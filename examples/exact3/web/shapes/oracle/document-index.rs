// Compare insertion IDs with nested site/source maps. Request-only misses
// must not add entries. Equal text at two sites has two distinct handles.
fn document_index(
    record: bool,
    i: usize,
    docs: &mut Shapes,
    sites: &mut BTreeMap<u32, BTreeMap<String, usize>>,
) {
    if i % 16 == 0 {
        *docs = Shapes::default();
        sites.clear();
    }
    let seed = (i as u32).wrapping_mul(0x348ad971);
    let site = match i % 8 {
        0 | 1 | 2 | 5 => 0,
        3 | 4 => u32::MAX,
        _ => seed % 11,
    };
    let text = match i % 8 {
        0 | 1 | 3 | 4 => "é\n\0".into(),
        2 => String::new(),
        5 => "é\n".into(),
        _ => format!("reader {seed} 😀"),
    };
    let state = snapshot(docs);
    let old = sites.get(&site).and_then(|m| m.get(&text)).copied();
    let query = old.map_or_else(|| "M".to_owned(), |id| format!("H{id}"));
    check(record, &[3, 1, site], &state, &text, &query);
    let reply = if old.is_none() {
        let id = docs.bodies.borrow().len();
        sites.entry(site).or_default().insert(text.clone(), id);
        docs.bodies
            .borrow_mut()
            .insert((Some(exact_plan::ActionsId(site)), text.clone()), id);
        format!("I{id}\n{}", snapshot(docs))
    } else {
        query
    };
    check(record, &[2, 1, site], &state, &text, &reply);
}
