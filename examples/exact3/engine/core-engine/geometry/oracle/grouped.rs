fn record_group(value: serde_json::Value) {
    use std::io::Write;
    let mut file = std::fs::OpenOptions::new().append(true).create(true)
        .open(std::env::var("CE_GROUPED").unwrap()).unwrap();
    writeln!(file, "{}", value).unwrap();
}

fn mapped(source: &str, map: &serde_json::Value) {
    let rows = map["nodes"].as_array().unwrap().iter()
        .filter_map(|node| node["bindings"].as_array()).flatten()
        .filter(|binding| binding["row"].as_str().is_some_and(|s| s.starts_with("padding_")))
        .map(|binding| (&binding["row"], &binding["origin"])).collect::<Vec<_>>();
    record_group(serde_json::json!([source,rows,"",""]));
}

fn refused_group(source: &str) -> String {
    let error = contract::compile(source).err().unwrap();
    record_group(serde_json::json!([source,[],error.id,error.message]));
    error.id
}
