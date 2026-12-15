#[test]
fn web_data_oracle_args() {
    let mut lines=Vec::new();
    for code in include_str!("cases.txt").split("\n---\n") {
        let compiled=contract::compile(code).unwrap();
        let plan=Plan::new(&compiled);
        let mut types=Vec::new();
        let mut fields=Vec::new();
        let mut names=String::new();
        for row in &plan.types {
            match row.kind {
                TypeKind::List | TypeKind::Option => types.extend([if row.kind==TypeKind::List {2}else{1},row.elem.map_or(u32::MAX,|t|t.0),0]),
                TypeKind::Record => {
                    types.extend([3,fields.len() as u32/3,row.fields.len]);
                    for id in row.fields.iter() {
                        let f=plan.field(id);
                        let n=plan.str(f.name);
                        fields.extend([f.ty.0,names.len() as u32,n.len() as u32]);
                        names.push_str(n);
                    }
                }
                _=>types.extend([0,0,0])
            }
        }
        for row in &plan.resources {
            for depth in [0,32,33] {
                let result=encode_arg(&plan,row.ty,"item",depth);
                lines.push(serde_json::json!([types,fields,names,row.ty.0,!plan.resource_pages.is_empty(),depth,result]).to_string());
            }
        }
    }
    lines.sort();
    lines.dedup();
    std::fs::write(std::path::PathBuf::from(std::env::var("WEB_OUTPUT").unwrap()).with_file_name("args.jsonl"),lines.join("\n")+"\n").unwrap();
}
