fn additional_cases() -> Vec<serde_json::Value> {
    let mut rows = vec![];
    let s = r#"{"reason":"compiler-artifact","target":{"name":"lib","other":false},"filenames":["x.a"]}"#;
    rows.push(json!(["artifact", s, "lib", artifact_archive(s, "lib")]));
    let s = r#"{"reason":"compiler-artifact","profile":{"name":"lib"},"filenames":["x.a"]}"#;
    rows.push(json!(["artifact", s, "lib", artifact_archive(s, "lib")]));
    let p = plan(0, "rust", "session");
    for l in ["\u{300}", "\u{80}\u{a1}\u{ad}\u{ae}", "\u{36f}\u{370}"] {
        rows.push(json!([
            "recipe",
            "out",
            p.target,
            p.catalogue,
            p.piece,
            0,
            l,
            core_archive_recipe("out", &p, Some(l)).unwrap()
        ]));
    }
    for app in ["hello", "shop", "notes", "tier2-text"] {
        use crate::selection as sel;
        let plan =
            contract::compile_path(&root().join(format!("apps/{app}/app.contract"))).unwrap();
        let (tier, stress, used, _, _) = super::core_product_tier2_plan_check(&plan);
        let vectors = exact_apple_stamp::vectors::needed(&plan);
        let obs = [
            !sel::tier2_text_promotions(&plan).is_empty(),
            sel::typography(&plan),
            sel::native_hints(&plan),
            sel::native(&plan, "Head"),
            sel::landmarks(&plan),
            sel::colour_scopes(&plan),
        ];
        let scene = obs[3..].iter().any(|v| *v);
        let headers = super::scene_headers(
            scene,
            vectors,
            obs[2],
            obs[1],
            sel::native(&plan, "Image"),
            tier,
        );
        let idx = if scene {
            3
        } else if obs[2] {
            2
        } else if obs[1] {
            1
        } else {
            0
        };
        let expected = exact_scene_images::TIER2_VECTORS_HEADERS[idx];
        rows.push(json!([
            "headers", app, obs, tier, stress, used, vectors, idx, headers, expected
        ]));
    }
    let opts = Options {
        simulator: false,
        development: false,
        reference: true,
    };
    for (id, build) in [
        build_core as fn(Options) -> Result<Product>,
        build_core_seed,
        build_tier2,
    ]
    .into_iter()
    .enumerate()
    {
        rows.push(json!([
            "reference",
            id,
            build(opts).err().unwrap().to_string()
        ]));
    }
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStrExt;
        let bad = Path::new(std::ffi::OsStr::from_bytes(&[0xff]));
        rows.push(json!([
            "bad_path",
            archive_path(bad).unwrap_err().to_string()
        ]));
    }
    rows
}
