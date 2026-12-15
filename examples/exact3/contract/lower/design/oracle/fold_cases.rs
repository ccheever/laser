#[test]
fn design_scheme_vectors() {
    use contract_syntax::DesignSource;
    let simple = include_str!("../tests/llp1245_regressions.rs")
        .split("const DESIGN: &str = \"")
        .nth(1)
        .unwrap()
        .split('"')
        .next()
        .unwrap()
        .replace("\\n", "\n");
    for (source,pkg) in [
        (simple.as_str(),false),
        ("forma t\n\ntheme\n  ink = #123456\n  smoke = #112233aa\n  paper = transparent\n",false),
        ("forma t\n\ntheme\n  ink = #222222 scheme=fixed\n  copy = ink\n  third = copy\n  other = #999999\n",false),
        ("forma t\n\ntheme\n  label = #222222 scheme=fixed\n  ink = -exact-label\n  other = #999999\n",false),
        ("forma t\n\naxes\n  tone = day | night\n\ntheme\n  ink = #123456\n    when tone=night: light-dark(#888888, #ffffff)\n  pop = #12345688\n    when tone=night: #777777\n",false),
        ("forma t\n\naxes\n  tone = day | night\n\ntheme\n  base = #333333 scheme=fixed\n  ink = base\n    when tone=night: #222222\n",false),
        ("forma t\n\ntheme\n  ink = pkg.ink\n",true),
        ("forma t\n\ntheme\n  ink = #cccccc\n",true),
        ("forma t\n\ntheme\n  ink = color(--p 1 0 0)\n",false),
    ] {
        let source_for=|text:&str,package:Option<String>| DesignSource{path:"app.forma".into(),home:"app.forma".into(),text:text.into(),source_id:1,bindable:false,package,root:None};
        let mut file=File::default();
        file.design=Some(source_for(source,None));
        if pkg { file.package_designs.push(source_for("forma pkg\n\ntheme\n  pkg.ink = #010203 scheme=fixed\n  pkg.paper = #eeeeee\n",Some("pkg".into()))); }
        let d=forma::parse(source).unwrap();
        let app=d.tokens.len();
        let mut d=packages::merge(Some(d),&file.package_designs).0.unwrap();
        stand_in_profiles(&mut d);
        let f=forma::check_design(d,vocab_ref()).unwrap();
        let (keys,data,values)=design_packet::scheme_rows(&f);
        let names:Vec<_>=f.design.tokens.iter().map(|t|&t.name.value).collect();
        let css:Vec<_>=f.tokens.iter().flat_map(|t|t.values.iter().map(|v|v.css())).collect();
        println!("DESIGN {}",serde_json::json!(["scheme",app,keys,data,values,names,css,one_scheme_tokens(&file)]));
    }
}

#[test]
fn design_fold_vectors() {
    for base in ["#111111", "missing"] {
        for strict in 0..8 {
            let d = forma::parse(&format!("forma t\n\ntheme\n  ink = {base}\n")).unwrap();
            let mut syn: Vec<_> = ["missing", "ink", "#112233", "color-mix(in srgb, ink, nope)"]
                .iter()
                .enumerate()
                .map(|(i, value)| scan::Synthetic {
                    expr: value.to_string(),
                    span: Span::point(i as u32, 1),
                    strict: strict & (1 << i) != 0,
                })
                .collect();
            let input: Vec<_> = syn.iter().map(|s| s.strict as u8).collect();
            let mut all = d.clone();
            for (i, s) in syn.iter().enumerate() {
                let at = |value: String| forma::At {
                    value,
                    line: SYNTHETIC + i as u32,
                    col: 1,
                };
                all.tokens.push(forma::Token {
                    name: at(format!("~{i}")),
                    kind: None,
                    value: at(s.expr.clone()),
                    whens: Vec::new(),
                    meta: Vec::new(),
                });
            }
            let lines = match forma::check_design(all, vocab_ref()) {
                Ok(_) => vec![],
                Err(e) => e.into_iter().map(|x| x.line).collect::<Vec<_>>(),
            };
            let mut said = Vec::new();
            let ok = fold(&d, &mut syn, &mut |diag, _| said.push(diag.line)).is_some();
            let kept: Vec<_> = syn.iter().map(|s| s.span.line).collect();
            println!(
                "DESIGN {}",
                serde_json::json!(["fold", input, lines, said, ok, kept])
            );
        }
    }
}
