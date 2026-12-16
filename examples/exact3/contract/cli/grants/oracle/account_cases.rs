/// Replay the grant boundary separately from the executable's target
/// selection. Some builds fail even before the warning pass is reached.
fn accounts() {
    let calls: serde_json::Value =
        serde_json::from_slice(&fs::read("account.json").unwrap()).unwrap();
    let mut builds = 0;
    let mut documents = 0;
    let mut refused = 0;
    let mut lookups = 0;
    let mut warnings = 0;
    for rows in calls.as_object().unwrap().values() {
        for row in rows.as_array().unwrap() {
            let root = fixture();
            if let Some(json) = row["manifest"].as_str() {
                fs::write(root.join("app.json"), json).unwrap();
            } else {
                fs::remove_file(root.join("app.json")).unwrap();
            }
            if let Some(js) = row["ts"].as_str() {
                fs::write(root.join("app.ts"), js).unwrap();
            }
            assert_eq!(
                ported::kept_names(&root),
                contract::kept_secret_names(&root)
            );
            for field in ["source", "watch"] {
                let Some(src) = row[field].as_str() else {
                    continue;
                };
                documents += 1;
                let Ok(file) = contract_syntax::parse(src) else {
                    refused += 1;
                    continue;
                };
                warnings += compare(&file, &root, None);
                for r in file.components.iter().flat_map(|c| &c.resources) {
                    for commands in [false, true] {
                        assert_eq!(
                            original::source_use(&file, &r.source, commands),
                            ported::source_use(&file, &r.source, commands),
                            "{field} {src:?}"
                        );
                        lookups += 1;
                    }
                }
            }
            fs::remove_dir_all(root).unwrap();
            builds += 1;
        }
    }
    println!(
        "builds {builds} documents {documents} refused {refused} lookups {lookups} warnings {warnings}"
    );
}
