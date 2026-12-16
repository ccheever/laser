fn additional_cases()->Vec<serde_json::Value>{
    let mut rows=vec![];
    let s=r#"{"reason":"compiler-artifact","target":{"name":"lib","other":false},"filenames":["x.a"]}"#;
    rows.push(json!(["artifact",s,"lib",artifact_archive(s,"lib")]));
    let s=r#"{"reason":"compiler-artifact","profile":{"name":"lib"},"filenames":["x.a"]}"#;
    rows.push(json!(["artifact",s,"lib",artifact_archive(s,"lib")]));
    let p=plan(0,"rust","session");
    for l in ["\u{300}","\u{80}\u{a1}\u{ad}\u{ae}","\u{36f}\u{370}"] {
        rows.push(json!(["recipe","out",p.target,p.catalogue,p.piece,0,l,core_archive_recipe("out",&p,Some(l)).unwrap()]));
    }
    rows
}
