include!("files_vector.rs");

// Supply completions to the private closure in files.rs. Keep the text
// identities alive so that a second allocation is observably different.
pub fn cases() {
    let mut store = DeclarationFiles::default();
    let mut held = Vec::<Arc<str>>::new();

    for (key, reply) in [
        ("original/exact.json", Some("original declaration")),
        ("original/exact.json", None),
        ("missing", None),
        ("missing", None),
        ("missing", Some("recovered")),
        ("original/exact.json", Some("changed")),
        ("original/exact.jsom", Some("near")),
        ("original/exact.jsonx", Some("")),
        ("missing", Some("new")),
        ("", Some("")),
        ("é", Some("π")),
        ("", None),
        ("original//./exact.json/", None),
        ("./missing", Some("dot")),
        ("././missing/", None),
        ("missing/.", None),
        (".", Some("current")),
        ("/", Some("root")),
        ("//.", None),
        ("../missing", Some("parent")),
        ("/missing", Some("absolute")),
        ("/missing/.", None),
    ] {
        let result = store.capture(Path::new(key), || {
            reply
                .map(str::to_owned)
                .ok_or_else(|| std::io::Error::from(std::io::ErrorKind::NotFound))
        });
        let value = result.as_deref().ok();
        let id = result
            .as_ref()
            .map(|arc| {
                if let Some(i) = held.iter().position(|v| Arc::ptr_eq(arc, v)) {
                    i
                } else {
                    held.push(arc.clone());
                    held.len() - 1
                }
            })
            .ok();
        println!(
            "{}",
            serde_json::json!([key, reply, store.opens, value, id])
        );
    }
    let mut store = DeclarationFiles::default();
    store.opens = u32::MAX as usize - 1;
    println!("{}", serde_json::json!([store.opens]));
    for reply in [None, None, Some("ok"), Some("late")] {
        let result = store.capture(Path::new("x"), || {
            reply
                .map(str::to_owned)
                .ok_or_else(|| std::io::ErrorKind::NotFound.into())
        });
        let value = result.as_deref().ok();
        println!(
            "{}",
            serde_json::json!(["x", reply, store.opens, value, value.map(|_| 0)])
        );
    }
}
