#[path = "query_input.rs"]
mod query_input;
fn query_cases() {
    fn visit(path: &std::path::Path, found: &mut Vec<std::path::PathBuf>) {
        for entry in std::fs::read_dir(path).unwrap() {
            let p = entry.unwrap().path();
            if p.is_dir() {
                visit(&p, found)
            } else if p.extension().is_some_and(|s| s == "contract") {
                found.push(p)
            }
        }
    }
    fn exercise(f: &contract_syntax::File) {
        let input = query_input::Calls::new(f);
        let mut ids = vec![];
        for e in routes::query_calls(f) {
            let at = input.refs.iter().position(|x| std::ptr::eq(*x, e)).unwrap();
            ids.extend((at as u32).to_le_bytes());
        }
        record(
            "query_calls",
            &input.words,
            &input.names,
            "",
            "",
            "",
            0,
            &ids,
        );
    }
    let root = std::path::PathBuf::from(std::env::var_os("RUST_TREE").unwrap());
    let mut files = Vec::new();
    for dir in ["apps", "contract/corpus", "contract/reference"] {
        visit(&root.join(dir), &mut files)
    }
    files.sort();
    let mut observed = 0;
    for path in files {
        let src = std::fs::read_to_string(path).unwrap();
        if src.contains("searchParam") {
            exercise(&contract_syntax::parse(&src).unwrap());
            observed += 1
        }
    }
    assert!(observed > 0);
    let mut f =
        contract_syntax::parse("component App\n  derive x = 1\n  view\n    text \"ok\"\n").unwrap();
    exercise(&f);
    let span = Span::point(4, 1);
    let call = |n: &str| Expr::Call(n.into(), vec![], span);
    let attr = Attr {
        name: "title".into(),
        value: call("searchParam"),
        written: true,
        span,
    };
    let mut decl = declaration(vec![row("/")]);
    decl.fields.push(attr.clone());
    decl.rows[0].fields.push(attr);
    f.routes = Some(decl);
    let c = &mut f.components[0];
    c.derives[0].expr = Expr::Call(
        "searchParam".into(),
        vec![call("SearchParam"), call("searchParam")],
        span,
    );
    c.view.push(Node::Element {
        tag: "text".into(),
        positional: vec![call("searchParam")],
        attrs: vec![],
        children: vec![],
        span,
        instance: 0,
    });
    f.members=Some(c.clone());
    exercise(&f);
}
