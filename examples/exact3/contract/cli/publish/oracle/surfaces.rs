#[path="plan_loan.rs"] mod plan_loan;
fn surfaces(root: &Path) {
    fs::create_dir_all(root.join(".shells")).unwrap();
    for doc in [
        "{}",
        "{\n\t\"\" [ [ ]\r\n}",
        "{\n\t\"\": []\r\n}",
        r#"{"a":{"b":[[]]}}"#,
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
fn shapes(){
    use exact_plan::TypeKind;
    let src=include_str!("../../../corpus/surface.contract");
    for perf in [false,true] {
        let text=if perf {src.replace("exactSurface","exactCanvasPerformance")}else{src.to_owned()};
        for mutation in 0..if perf {5}else{4}{
            let mut p=contract::compile(&text).unwrap();
            if mutation==1{p.resources[0].args.len=0;}
            if mutation==2{let ty=p.resources[0].ty;p.types[ty.0 as usize].kind=TypeKind::Number;}
            if mutation==3{p.surfaces.clear();}
            if mutation==4 {
                // A record without requested metrics is valid. Isolate that
                // row from the unrelated invalid fields on later resources.
                p.resources.truncate(1);
                let ty=p.resources[0].ty;
                p.types[ty.0 as usize].fields.len=0;
            }
            let row=&p.resources[0];
            let name=exact_plan_analysis::surface_record::surface_name(&p,row);
            let valid=exact_plan_analysis::canvas_performance::validate(&p,row.ty).is_ok();
            let used=p.surfaces.iter().any(|s|Some(p.str(s.name))==name);
            let error=match surface::shape(&p){
                Ok(())=>String::new(),
                Err(BakeError::Lint{message,..})=>message,
                other=>panic!("{other:?}"),
            };
            let detail=exact_plan_analysis::canvas_performance::validate(&p,row.ty).err().unwrap_or_default();
            let got=match surface::shape(&p){
                Ok(())=>5,
                Err(BakeError::Lint{message,..}) if message.contains("takes exactly one")=>1,
                Err(BakeError::Lint{message,..}) if message.contains("must be `as shape`")=>2,
                Err(BakeError::Lint{message,..}) if message.contains("not used by a canvas")=>4,
                Err(BakeError::Lint{message,..}) if message.contains("has no field")=>3,
                other=>panic!("{other:?}"),
            };
            println!("{}",json!(["shape",p.str(row.source),name.is_some(),p.type_(row.ty).kind==TypeKind::Record,valid,used,got,p.str(row.name),name.unwrap_or(""),detail,error,plan_loan::surface_loan(&p)]));
        }
    }
}
