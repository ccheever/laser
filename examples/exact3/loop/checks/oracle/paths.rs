pub(super) fn harvest_paths(rows: &mut Vec<serde_json::Value>){
    for path in ["/a","../a","./x","a/.././b",".","..","a/../../b","a/b/c/..","a//b/","a/..",""] {
        rows.push(serde_json::json!(["normalize",path,normalize(Path::new(path))]));
    }
    // INCLUDE_EXPRESSION
    for text in [
        "", "include!(\"abc\")", "include_str!(r##\"../a\"##)", "include_bytes! ( \"../../b\" )",
        "# [ path = \"x\" ]", "#[path=\"a\"]\r\ninclude!\n( \"b\")", "#[path=\"x\"",
        "include!(concat!(env!(\"CARGO_MANIFEST_DIR\"), \"/hi\"))",
        "include_str! ( concat! (env! ( \"CARGO_MANIFEST_DIR\" ),\"\" )",
        "include!(r\"\") include_str !(\"a\") include!(\"a\nb\")include!(\"/b\")",
        "include!(env!(\"abc\"))", "#[path = \"a\" ] include!(\"c\"", "include!\u{2003}(r#\"b\"#)",
    ] {
        let captures:Vec<_>=include.captures_iter(text).map(|c| {
            let first=c.get(0).unwrap().start();
            let value=c.get(1).or(c.get(2)).or(c.get(3)).unwrap();
            [1+text[..first].matches('\n').count(),if c.get(3).is_some(){2}else{1},value.start(),value.len()]
        }).collect();
        rows.push(serde_json::json!(["include",text,captures]));
    }
}
