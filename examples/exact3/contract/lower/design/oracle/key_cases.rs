#[test]
fn design_keys() {
    for rows in [
        vec![],
        vec![("x", 0), ("x", 1), ("x", 2), ("x", 3), ("x", 2)],
        vec![
            ("label", 1),
            ("-exact-label", 1),
            ("LABEL", 1),
            ("label", 0),
            ("LABEL", 0),
        ],
        vec![("東京", 0), ("💧", 0), ("東京", 0), ("", 0), ("", 0)],
        vec![("a", 0), ("q", 0), ("A", 0), ("Q", 0), ("a", 0), ("A", 0)],
    ] {
        let mut map = std::collections::BTreeMap::new();
        let mut first = vec![];
        let mut ids = vec![];
        for (i, &(text, mode)) in rows.iter().enumerate() {
            let key = if mode == 1 {
                role_named(text).map(|r| Ok(r.0)).unwrap_or(Err((0, text)))
            } else {
                Err((mode, text))
            };
            ids.push(*map.entry(key).or_insert_with(|| {
                first.push(i);
                first.len() - 1
            }));
        }
        println!("DESIGN {}", serde_json::json!(["keys", rows, ids, first]));
    }
}
