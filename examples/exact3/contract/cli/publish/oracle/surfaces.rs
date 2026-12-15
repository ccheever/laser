fn surfaces(root: &Path) {
    fs::create_dir_all(root.join(".shells")).unwrap();
    for doc in [
        "{}",
        "null",
        "[]",
        r#"{"bad":{}}"#,
        r#"{"bad":[{"name":42}]}"#,
        r#"{"bad":[null]}"#,
        r#"{"bad":[{}]}"#,
        r#"{"x":[{"name":null}]}"#,
        r#"{"x":[{"name":"ok"},{"name":"ok"}],"y":[]}"#,
        r#"{"b":[{"name":"å\n","x":{"v":[true,2]}}],"a":[{"n\u0061me":"a\"b"}]}"#,
        r#"{"x":null,"x":[{"name":"old","name":"new"}]}"#,
        r#"{"a":{"Shift":["go","stop"],"1":[]},"b":{}}"#,
        r#"{"a":{"x":["a",4]}}"#,
        r#"{"x":{"p":false},"x":{}}"#,
        "   { \"b\" : [ ], \"a\": [] }",
        "{",
        "[1,]",
        "true false",
        "",
        r#"{"x":[{"name":"x"}],"a":[{"name":"z","extra":[1,{"name":"no"}]}]}"#,
        r#"{"a":{"\u0062":["🤝","}\\"]}}"#,
    ] {
        fs::write(root.join(surface::SURFACE_ARGUMENTS_FILE), doc).unwrap();
        fs::write(root.join(".shells/keys.json"), doc).unwrap();
        let args = surface::arguments(root)
            .map(|v| serde_json::to_string(&v.unwrap()).unwrap())
            .map_err(|e| e.message);
        println!("{}", json!(["args", doc, args]));
        println!(
            "{}",
            json!([
                "keys",
                doc,
                serde_json::to_string(&surface::keys(root)).unwrap()
            ])
        );
    }
    fs::remove_dir_all(root).unwrap();
}
