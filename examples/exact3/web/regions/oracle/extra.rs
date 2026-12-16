#[cfg(test)]
#[test]
fn web_regions_extra() {
    use serde_json::json;
    let mut cases = vec![];
    // Single-call and paged adapters run against the same unmodified
    // Rust functions. Split a marker, a multibyte scalar and "-->".
    let large="p".repeat(65534)+"-->雪</script>\u{2028}\u{1}\u{2}\u{3}\u{4}\"~K~\"";
    let source="π".repeat(32766)+"/*region.data*//*region.kernel*//*region.source*/";
    let custom="y".repeat(65531)+"/*integrity{*/A/*}else{*/B/*}integrity*/";
    let rows=[[json!({large.clone():[true,null,[1.25,-1,u64::MAX],{},[]]}),json!(large),json!(false)]];
    let wide=vec![[json!(0),json!(null),json!([])];7400];
    cases.push(json!(["paged",quote_rows(&rows),quote_rows(&wide),
        loader_from(&source,"k",&large,"",Some("src"),false),
        loader_template(&custom,false,false,false,false,true),
        continuation_declaration(&large),
        loader(&large,&large,&large,None,true,true,false,false,&large)]));
    let mut published=Files::new();
    let path=chunk(&mut published,"a()\n");
    cases.push(json!(["file",path,published]));
    let source = include_str!("../tests/form.rs")
        .split("fn a_literal_form_entry_defers_other_route_views").nth(1).unwrap()
        .split("const SOURCE: &str = r#\"").nth(1).unwrap()
        .split("\"#;").next().unwrap();
    let scratch = tempfile::tempdir().unwrap();
    let app = scratch.path();
    std::fs::write(app.join("app.json"),
        r#"{"name":"Page scaling","app":{"id":"com.example.pages","name":"Page scaling"}}"#).unwrap();
    std::fs::write(app.join("app.contract"), source).unwrap();
    let out = app.join("deferred");
    let release = crate::build(&crate::Build {
        app: app.into(), out: out.clone(), development: false, fragment: None,
    });
    assert_eq!(release.exit_code, 0, "{:#?}", release.findings);
    cases.push(json!(["publication",release.result["regions"],
        std::fs::read_to_string(out.join("form/index.html")).unwrap(),
        std::fs::read_to_string(out.join("index.html")).unwrap()]));

    let alias = source.replace("top(nav)", "picked")
        .replace("  view\n","  derive picked = top(nav)\n  view\n");
    for text in [source, &alias] {
        let compiled = contract::compile(text).unwrap();
        let plan = Plan::new(&compiled);
        let docs = vec![("/".into(),"index.html".into()),("/form".into(),"form/index.html".into()),
                        ("/missing".into(),"404.html".into())];
        let tabs = crate::tab_keys::select(&plan);
        cases.push(json!(["plan",included(&plan,None,None),
            handlers(&plan).iter().map(|e|*e as u8).collect::<Vec<_>>() ]));
        let cover = drafts::cover_cases(&plan,&Census::default());
        cases.push(json!(["cover",cover]));
        cases.push(json!(["literal", literal::admitted(&plan,&docs,&Census::default(),&tabs),
            literal::opening(&plan),drafts::navigation_manifest(&plan,"{}")]));
    }
    let timer = r#"routes nav
  home "/" render=build
  item "/item" render=request
component App
  state count = 0
  action increment
    count = count + 1
  task timer when top(nav).name == "home"
    after(300, increment)
  view
    column
      if top(nav).name != "home"
        text "Item"
      text count.toString()
"#;
    let compiled = contract::compile(timer).unwrap();
    let plan = Plan::new(&compiled);
    for url in ["/", "/item"] {
        let runner = projection::boot(compiled.clone(),url).unwrap();
        let mut script=cold::ColdScript::inline(String::new());
        let result=cold::attach_stack(&plan,0,Some(&runner),&mut script,false,true);
        cases.push(json!(["settled",result,script.code]));
        cases.push(json!(["timer", cold_timers(&plan,&runner,true), selection(&plan,&runner),
            only_route_names(&plan,plan.timers[0].gate,plan.router.unwrap().0 as u64)]));
    }
    let keyed = include_str!("../tests/fixtures/covered-request.contract");
    let query=keyed.replace("text top(nav).name",r#"text searchParam(top(nav), "q")"#);
    let compiled=contract::compile(&query).unwrap();
    for literal in [true,false] {
        cases.push(json!(["manifest",drafts::manifest_cases(&Plan::new(&compiled),literal).unwrap()]));
    }
    let (head,tail) = keyed.split_at(keyed.find("      for tab in").unwrap());
    let guarded = format!("{head}      if top(nav).name == \"home\":\n{}",
        tail.lines().map(|line|format!("  {line}\n")).collect::<String>());
    let fragment = keyed.replace("text top(nav).name", "text top(nav).fragment");
    for text in [keyed, &guarded, &fragment] {
        let compiled = contract::compile(text).unwrap();
        let plan = Plan::new(&compiled);
        let mut sparse=plan.selection();
        sparse.facts.route_arms=Some(BTreeMap::from([(SPARSE_NAME_GUARDS,0)]));
        let sites=plan.regions.iter().map(|r|route_candidates(&sparse,r.parent,r.arm)).collect::<Vec<_>>();
        cases.push(json!(["sparse-sites",sites]));
        cases.push(json!(["keyed",guarded_frames(&plan),admit_stack_entry(&plan).is_err(),
            reads_entry_fragment(&plan,codes(&plan))]));
    }
    std::fs::write(std::env::var_os("REGION_OUTPUT").unwrap(),serde_json::to_vec(&cases).unwrap()).unwrap();
}
