// Compare the exact error and all surviving bundle bytes after each failure.
#[path = "../src/build/dist_original.rs"]
mod stock_delivery;

fn effects(plan: &[u8]) {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    let bundle = root.join("result");
    let mut compared = 0;
    for blocked in [
        "source",
        "delivery.json",
        "delivery-assets.json",
        "hello.plan",
        "launch.exls",
        "app.ibc",
        "stale",
        "ok",
    ] {
        let run = |stock: bool| {
            fs::create_dir(&bundle).unwrap();
            if blocked != "source" {
                fs::write(root.join("app.ibc"), b"IBC2-payload").unwrap();
            }
            match blocked {
                "source" | "ok" => (),
                "stale" => fs::create_dir(bundle.join("launch.exls")).unwrap(),
                name => fs::create_dir(bundle.join(name)).unwrap(),
            }
            let stage = if stock {
                stock_delivery::stage_bundle_assets
            } else {
                delivery::stage_bundle_assets
            };
            let input = if blocked == "stale" { &b"plan"[..] } else { plan };
            let ans = stage(&bundle, root, Some(b"{}"), None, input, true)
                .map_err(|e| e.to_string());
            let files: BTreeMap<_, _> = fs::read_dir(&bundle)
                .unwrap()
                .map(|entry| {
                    let f = entry.unwrap();
                    (f.file_name(), fs::read(f.path()).ok())
                })
                .collect();
            fs::remove_dir_all(&bundle).unwrap();
            (ans, files)
        };
        let expected = run(true);
        assert_eq!(expected.0.is_ok(), matches!(blocked, "stale" | "ok"));
        assert_eq!(run(false), expected, "{blocked}");
        compared += 1;
    }
    eprintln!("stage effects {compared}");
}
