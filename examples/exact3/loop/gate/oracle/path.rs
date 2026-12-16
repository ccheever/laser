fn lo_paths() -> regex::Regex {
    let src = include_str!("gate.rs");
    let regex = src.split_once("let paths = regex::Regex::new(").unwrap().1;
    regex::Regex::new(regex.split_once("r#\"").unwrap().1.split_once("\"#").unwrap().0).unwrap()
}

#[test]
fn lo_gate_paths() {
    let regex=lo_paths();
    let mut rows = Vec::new();
    for s in ["file://", "\\\\", "Z:/", "z:/", "A:/", "a:/", "1:/", "1:\\p", "~", "~user", "", "no path", "/tmp/a", "dir/a", "word/x", "a:/b", "X:\\demo",
        "file:///root", "file://C:/root", "file://src/lib", "\\\\share\\p",
        "https://example.org/a?name=/keep, /hide", "http://x/a:/b",
        "(~/repo),~user/tmp; /foo:9", "a\n/foo\n//", "x\u{2003}/π",
        "=/a;\n</b> [/c] '/d' \"/e\"", "x=/a,/b,</c> /{a}",
        "~a/b", "~/", "a~/x", "a=/x[y] /a:b", " http://", "HTTP://x",
        "x:./foo", "x: /a#b /c?d", "/ /a// /b", "http:///x</z>"] {
        rows.push(serde_json::json!([s,relative_diagnostic(s,&regex)]));
    }
    for x in 0..128u8 {
        let token=format!("a{}/a{}b",x as char,x as char);
        rows.push(serde_json::json!([token,relative_diagnostic(&token,&regex)]));
    }
    fs::write(std::env::var("LO_GATE_PATHS").unwrap(),serde_json::to_string_pretty(&rows).unwrap()+"\n").unwrap();
}
