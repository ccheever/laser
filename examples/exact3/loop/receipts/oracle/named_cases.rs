// Exercise the real Inputs::changed_readers and Units::select together.
// Only the stock build writes the oracle. The adapter reads it.
#[test]
fn named_contract() {
    let mut cases = Vec::new();
    for width in [0, 1, 2, 63, 64, 65] {
        let mut units = crate::units::empty_for_controls();
        for index in 0..width {
            let mut u: Unit = toml::from_str(&format!("gate={}\ncheck='true'", index % 3 != 1)).unwrap();
            u.id = format!("u{index}");
            u.whole_tables = index % 5 == 0;
            u.paths.push("source".into());
            units.units.push(u);
        }
        let inputs = Inputs {
            entries: [
                ("Cargo.lock", ["a","644","","","b","644"]),
                ("Cargo.toml", ["a","755","","","a","644"]),
                ("copied/same.toml", ["a","644","","","a","644"]),
                (SETTINGS, ["c","644","","","d","644"]),
                ("source", ["a","644","","","b","644"]),
            ].map(|(p,e)| (p.to_owned(), e.map(str::to_owned))).into(),
            tables: [
                ("a".into(), toml::Value::String("left".into())),
                ("b".into(), toml::Value::String("right".into())),
                ("c".into(), toml::from_str("[settings]\nhourly_jobs=1").unwrap()),
                ("d".into(), toml::from_str("[settings]\nhourly_jobs=2").unwrap()),
            ].into(),
            ignored: Default::default(), ignored_links: Default::default(),
            common: Default::default(), locks: Default::default(),
        };
        let map = inputs.changed_readers(&units);
        for path in ["Cargo.lock","Cargo.toml","copied/same.toml",SETTINGS,"source","scripts/gate"] {
            let changed = BTreeSet::from([path.to_owned()]);
            let v = units.select(&changed, |_| false, false, Some(&map));
            cases.push(serde_json::json!([width,path,v.gate,v.hourly,v.widened]));
        }
    }
    if let Ok(file) = std::env::var("LO_NAMED") {
        std::fs::write(file,serde_json::to_vec(&cases).unwrap()).unwrap();
    } else {
        assert_eq!(cases,serde_json::from_slice::<Vec<serde_json::Value>>(include_bytes!("named.json")).unwrap());
    }
}
