// Appended only to the reference module, after all unmodified suites.
#[test]
fn routespec_diagnostics() {
    let dir = tempfile::tempdir().unwrap();
    let app = dir.path();
    let entry = app.join("app.contract");
    let mut compared = 0;
    for body in [
        "text \"plain\"",
        "text top(nav).url",
        "text top(nav).fragment",
        "column\n      text top(nav).url\n      text top(nav).fragment",
        "column\n      if top(nav).url == \"/\":\n        text \"home\"",
        "column\n      if top(nav).fragment == \"abc\":\n        text \"anchor\"",
    ] {
        let source = format!("routes nav\n  home \"/\"\ncomponent App\n  view\n    {body}\n");
        std::fs::write(&entry, source).unwrap();
        let (raw, map) = contract::compile_path_mapped(&entry).unwrap();
        let plan = Plan::new(&raw);
        for snapshot in [false, true] {
            let expected = admit(&plan, &map, app, snapshot);
            let actual = super::admit(&plan, &map, app, snapshot);
            assert_eq!(actual, expected, "{body} snapshot {snapshot}");
            compared += 1;
        }
        if body != "text \"plain\"" {
            continue;
        }
        // Probe the region-only and missing-source branches independently.
        for (i, label) in ["query", "fragment", "url", "query or fragment"]
            .iter()
            .enumerate()
        {
            for id in [None, Some(0), Some(12345)] {
                let d = reject(label, id, &map, app);
                let error = id.and_then(|site| provenance::range(&map, site, app).err());
                let site = id.map_or(0, |v| v as u32 + 1);
                let failure = error.as_deref().unwrap_or("").as_bytes();
                let mut dst = vec![0; d.message.len() + 1 + d.fixes[0].title.len()];
                let n = super::k::web_routespec_diagnose(i as u32 + 1, site, failure, &mut dst)
                    .unwrap();
                assert_eq!(n, dst.len() as i64);
                assert_eq!(
                    dst,
                    format!("{}\0{}", d.message, d.fixes[0].title).as_bytes()
                );
                assert_eq!(
                    super::k::web_routespec_diagnose(i as u32 + 1, site, failure, &mut dst[1..])
                        .unwrap(),
                    -1
                );
                compared += 1;
            }
        }
    }
    assert_eq!(compared, 24);
    println!("{compared} URL admission and diagnostic comparisons matched");
}
