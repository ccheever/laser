// A key is part of the Rust-visible map. A pre-call skip, a discarded K
// answer, or a K call followed by a Rust replacement cannot supply 'j'.
fn file_probe() {
    let name = std::env::var("CHANGE_PUBLICATION").unwrap();
    let mut files = Files::from([("k".into(), b"abc".to_vec())]);
    let actual = match name.as_str() {
        "web_publication_collect" =>
            publication_files::collect(&files, None, &[], &[], false, false).0,
        "web_publication_seal" => {
            let docs = BTreeSet::from(["k".into()]);
            let got = publication_files::seal(&files, &docs, &BTreeMap::new(), None).0;
            files.get_mut("k").unwrap().extend(output::DOCUMENT_END.as_bytes());
            got
        },
        "web_publication_missing" => {
            let got = publication_files::missing(&files, "en", false, false);
            files.entry("404.html".into()).or_insert_with(|| {
                let mut page = projection::Page::default();
                page.html.push_str("<h1>Not found</h1>");
                (output::open_document("Not found","en",&page,("",""),"",false)
                    + output::DOCUMENT_END).into_bytes()
            });
            got
        },
        "web_publication_provenance" => {
            let got = publication_files::Elements::default().provenance(&files, "h", true, false);
            let table = Provenance { version:1, inputs_sha256:"h".into(), elements:BTreeMap::new() };
            files.insert("provenance.json".into(), serde_json::to_vec(&table).unwrap());
            got
        },
        _ => unreachable!()
    };
    let answer = if cfg!(rust_answer) && name!="web_publication_missing" { files.clone() } else { actual };
    let (key, body) = files.pop_first().unwrap();
    let mut changed = key.into_bytes();
    changed[0] ^= 1;
    files.insert(String::from_utf8(changed).unwrap(), body);
    std::assert_eq!(answer, files, "consumer returned the Rust answer");
    eprintln!("consumer observed {name}");
    std::process::exit(17);
}
