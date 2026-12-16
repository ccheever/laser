#[test]
fn harvest_origin_vectors_admission(){
    use serde_json::json;
    let mut rows=vec![];
    let (shape,declaration)=ORIGIN.split_at(ORIGIN.find("collection").unwrap());
    let (collection,component)=declaration.split_at(declaration.find("component").unwrap());
    let bom=format!("\u{feff}{collection}{shape}{component}");
    for (key,text,authority,tag,drawers) in [
        ("served",SERVED,2,0,false),
        ("core",ORIGIN,0,2,false),
        ("resident",ORIGIN,0,1,false),
        ("canvas",&canvas_source(),0,0,true),
        ("bom",bom.as_str(),0,0,false),
    ] {
        let app=App::new(&format!("vector-{key}"),text);
        if drawers{
            fs::create_dir(app.0.join("data")).unwrap();
            fs::write(app.0.join("data/Cargo.toml"),"not a Cargo package").unwrap();
        }
        let compiled=contract::compile_path_collection_mapped(&app.source()).unwrap();
        let name=compiled.plan.declaration().name.clone();
        let range=origin::collection_declaration_range(&compiled.map).unwrap();
        let (_,data,span)=compiled.map.collection_source().unwrap();
        let bytes=range.start as u64|((range.end as u64)<<32);
        rows.push(json!(["range",[data,span.line,span.col,span.end_col],bytes]));
        let target=match tag{
            1=>origin::Target::Resident,2=>origin::Target::Core,
            _=>origin::Target::Standalone(&app.0,false),
        };
        let selected=origin::Origin::select(&app.source(),target,compiled,origin::collection_declaration_range);
        let (code,error)=match selected{
            Ok((_,o))=>(6,o.window_refusal(&app.source())),
            Err(e)=>(match key{"served"=>1,"resident"=>3,"core"=>4,"canvas"=>5,_=>panic!()},e),
        };
        let Failure::Findings(findings)=error else {panic!()};
        rows.push(json!(["message",[code,authority,true,"source",name,""],findings[0].message]));
        rows.push(json!(["select",[tag,authority,drawers],if code==6{0}else{code}]));
    }
    let output=std::path::PathBuf::from(std::env::var_os("ORIGIN_VECTORS").unwrap());
    fs::write(output.with_extension("admit"),serde_json::to_vec(&rows).unwrap()).unwrap();
}
