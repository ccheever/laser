#[test]
fn web_split_harvest() {
    use serde_json::json;
    let mut cases=Vec::new();
    for app in ["apps/notes","apps/web-fixture/routes","web/tests/route-loading/read-routes","web/tests/route-loading/stack-routes","apps/shop"] {
        let path=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join(app).join("app.contract");
        let checked=contract::compile_path_mapped_with_omissions(&path,false).unwrap();
        let plan=Plan::new(&checked.0);
        let (v,routes,derives,params)=selector_rows(&plan);
        let args=json!([v.nodes,v.regions,v.arms,v.strs,v.text,plan.code.to_vec(),routes,derives,params]);
        for i in 0..plan.regions.len() {
            let value=route_test(&plan,i);
            let expected=value.map_or(0,|s|1+plan.routes.iter().position(|r|plan.str(r.name)==s).unwrap());
            cases.push(json!(["selector",app,i,args,expected]));
        }
    }
    std::fs::write(std::env::var("SPLIT_SELECTORS").unwrap(),serde_json::to_vec(&cases).unwrap()).unwrap();
}
