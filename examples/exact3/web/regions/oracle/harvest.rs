#[cfg(test)]
#[test]
fn web_regions_harvest() {
    use serde_json::json;
    let mut cases = vec![];
    for press in [false,true] {
        for flags in 0u32..64 {
            let has=|bit:u32| flags&bit!=0;
            let rows=PressRows {
                aliases:has(2),single:has(4),sources:Default::default(),
                manifest:"const rows=['π'];".into()
            };
            let output=loader("a\"<-->\u{2028}","const full=[];","hint();",press.then_some(&rows),
                              has(1),has(8),has(32),has(16),"capture();").unwrap();
            cases.push(json!(["boot",press,flags,output]));
            if flags<32 {
                cases.push(json!(["template",press,flags,loader_template(
                    if press {PRESS_LOADER} else {LOADER},has(1),has(2),has(4),has(8),has(16))]));
            }
        }
    }
    for path in ["","regions/","regions/a-b_c.js","regions/regions/-.js.js","..//π.js","x.js/","regions/a--><\u{2029}.js"] {
        cases.push(json!(["sri",path,sri_of(path),cold::verified(path),continuation_declaration(path)]));
    }
    for shells in [0,7,8,9] {
        for (docs,routes) in [(0,0),(1,8190),(1,8191),(8,1021),(8,1022),(8,1023),(65536,65536)] {
            cases.push(json!(["share",shells,docs,routes,share_url(shells,docs,routes)]));
        }
    }
    for path in ["","a","a/b","a/b/","a/c","a/b/c","a/bb","a/bb/c","A/b","α"] {
        for file in ["a","a/b","a/b/","a/c","a/bb","a/b/c","α/x"] {
            let a=Files::from([(path.into(),vec![])]);
            let b=Files::from([(file.into(),vec![])]);
            cases.push(json!(["overlap",path,file,literal::overlaps(&a,&b)]));
        }
    }
    let inputs=include_str!("scalar_region_tests.rs");
    for source in inputs.split("let source = r#\"").skip(1).map(|s|s.split("\"#;").next().unwrap()) {
        let compiled=contract::compile(source).unwrap();
        let plan=Plan::new(&compiled);
        let runner=projection::boot(compiled.clone(),"/").unwrap();
        cases.push(json!(["plan",source,eligible(&plan),data_eligible(&plan),can_defer(&plan),
                          selection(&plan,&runner),handler_count(&plan)]));
    }
    std::fs::write(std::env::var_os("REGION_OUTPUT").unwrap(),serde_json::to_vec(&cases).unwrap()).unwrap();
}
