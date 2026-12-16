fn asset_data(
    names: &[(&str, &str)],
    roots: &[Option<&str>],
    files: &[&str],
) -> (contract::forma_params::AppParams, contract::SourceGraph) {
    let mut app = contract::forma_params::AppParams::default();
    for root in roots {
        app.packages.push(contract_syntax::DesignSource {
            path: "d".into(),
            home: "home".into(),
            text: "".into(),
            source_id: 0,
            bindable: false,
            package: None,
            root: root.map(String::from),
        });
    }
    let graph = contract::SourceGraph {
        owners: names
            .iter()
            .map(|&(name, path)| contract::Package {
                name: name.into(),
                root: path.into(),
                manifest: "".into(),
                version: "".into(),
            })
            .collect(),
        sources: vec![],
        packages: vec![],
        consulted: files.iter().map(|f| f.into()).collect(),
        errors: vec![],
    };
    (app, graph)
}
fn asset_vectors() {
    let owners = [
        ("é", "a"),
        ("bb", "a/b"),
        ("a", "bb"),
        ("a", "b"),
        ("a", "b/c"),
        ("d", "package"),
        ("x", "a/./"),
        ("a", "b"),
        ("a", "b/a"),
        ("a", "a/b/c"),
        ("a", "a"),
        ("a", "ab"),
        ("a", "a/a"),
    ];
    let roots = [Some("a/"), None, Some("c"), Some("a/b")];
    let paths = [
        "a/assets/a",
        "a/assets",
        "a/assets2/",
        "a/assets/a/b",
        "a/b/assets/q",
        "c/assets/f",
        "assets",
        "b/assets/./q",
        "c/assett/end",
        "b/asset",
        "package/assets/z",
    ];
    for n in 0..=owners.len() {
        let (app, graph) = asset_data(
            &owners[..n],
            &roots[..n % 5],
            &paths[..n % (paths.len() + 1)],
        );
        let mut expected = if n % 4 == 0 {
            json!({})
        } else {
            json!({"packages":vec![json!({});n%4]})
        };
        let input = asset_adapter::encode(
            &app,
            &graph,
            expected
                .get("packages")
                .and_then(Value::as_array)
                .map_or(0, Vec::len),
        );
        let mut actual = expected.clone();
        packages::assets(&app, &mut expected, &graph);
        asset_adapter::assets(&app, &mut actual, &graph);
        assert_eq!(actual, expected);
        let plan = expected_requests(&app, &graph, n % 4);
        probe::check(28, &plan, || asset_adapter::plan(&input));
        println!("{}", json!([input, plan.to_string()]));
    }
}

// Supply an independent expectation for the intermediate host read list in
// addition to the actual unmodified packages::assets answer.
fn expected_requests(
    app: &contract::forma_params::AppParams,
    g: &contract::SourceGraph,
    listed: usize,
) -> Value {
    use std::path::Path;
    let roots: Vec<_> = app
        .packages
        .iter()
        .map(|p| p.root.as_deref().map(Path::new))
        .collect();
    let under = |root: &Path| {
        let assets = root.join("assets");
        g.sources
            .iter()
            .map(|s| &s.path)
            .chain(&g.consulted)
            .enumerate()
            .filter_map(|(i, p)| p.starts_with(&assets).then_some(i))
            .collect::<Vec<_>>()
    };
    let mut output = vec![];
    for (i, root) in roots.iter().take(listed).enumerate() {
        if let Some(root) = root {
            output.push(json!([i, null, under(root)]));
        }
    }
    let mut owners: Vec<_> = g
        .owners
        .iter()
        .enumerate()
        .filter(|(_, o)| !roots.contains(&Some(o.root.as_path())))
        .map(|(i, o)| (&o.name, &o.root, i))
        .collect();
    owners.sort();
    for (name, root, i) in owners {
        output.push(
            json!([roots.len()+i,{"file":format!("{name}/assets/"),"package":name},under(root)]),
        );
    }
    Value::Array(output)
}
fn generate_assets(limit: usize) {
    let mut seed = 7132u64;
    let mut next = || {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        (seed >> 32) as usize
    };
    for i in 0..limit {
        let path = format!("{}/{}", char::from((i % 256) as u8), next());
        let owner = format!("n{}/\n{}", i % 5, char::from((next() >> 8) as u8));
        let roots = [Some(path.as_str()), None, Some("/other")];
        let names = [
            (owner.as_str(), path.as_str()),
            ("z", "root"),
            ("a", "root/dir"),
            ("a", "root"),
            ("a", "root"),
        ];
        let file = format!("{path}/assets/{}", next());
        let files = [
            file.as_str(),
            "root/assets2/x",
            "root/assets/y",
            "root/dir/assets",
            "/other/./assets/a",
        ];
        let (app, g) = asset_data(
            &names[..next() % 6],
            &roots[..next() % 4],
            &files[..next() % 6],
        );
        let mut expected = if i % 3 == 0 {
            json!({})
        } else {
            json!({"packages":vec![json!({});next()%4]})
        };
        let mut actual = expected.clone();
        packages::assets(&app, &mut expected, &g);
        asset_adapter::assets(&app, &mut actual, &g);
        assert_eq!(actual, expected, "asset {i}");
    }
    println!("{}", json!({"accepted":limit,"seed":7132}));
}
