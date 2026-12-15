use exact_tui_stub::wire;

fn table(name: &str, values: &[u32]) {
    println!(
        "\tvar {name}: FixedArray[u32, {}]=fixed_new()",
        values.len().max(1)
    );
    for (i, n) in values.iter().enumerate() {
        println!("\t{name}[{i}]={n}");
    }
}

fn signatures() {
    let src = include_str!("../tests/tui_integration.rs");
    let fixtures = src.split("let contract_src = r#\"").skip(1);
    for (id, fragment) in fixtures.enumerate() {
        let contract = fragment.split_once("\"#;").unwrap().0;
        let path = std::env::temp_dir().join(format!("oracle-signature-{id}.contract"));
        std::fs::write(&path, contract).unwrap();
        let plan = contract::compile_path_terminal(&path).unwrap();
        std::fs::remove_file(path).unwrap();
        let mut names = String::new();
        let mut rows = Vec::new();
        let mut keys = vec!["", "unknown", "get", "getFeed\0", "é"];
        for row in plan.sources.iter() {
            let name = plan.str(row.name);
            keys.push(name);
            names.push_str(name);
            rows.extend([
                names.len() as u32,
                row.params.start,
                row.params.len,
                row.ty.0,
            ]);
        }
        let params: Vec<_> = plan.source_params.iter().map(|p| p.ty.0).collect();
        println!("pub fn test_tui_signature_{id}() -> bool:");
        table("rows", &rows);
        table("params", &params);
        for (i, s) in keys.into_iter().enumerate() {
            let mut answer = Vec::new();
            if let Some((args, result)) = wire::source_signature(&plan, s) {
                answer.push(result.0);
                answer.extend(args.iter().map(|t| t.0));
            }
            table(&format!("ans{i}"), &answer);
            println!(
                "\tif not tui_signature_case(names: {},rows: rows.as_slice(),params: params.as_slice().take({}),key: {},want: ans{i}.as_slice().take({})): return false",
                bytes(&names),
                params.len(),
                bytes(s),
                answer.len()
            );
        }
        println!("\treturn true");
    }
}
