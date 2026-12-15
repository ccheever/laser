#[test]
fn web_data_oracle_esm() {
    let mut lines=Vec::new();
    let route="function routeGates(){for(const [index,row]of resources.entries()){}forced.clear();}";
    for input in [route,&route.repeat(2),"function routeGates(x){forced.clear();}","forced.clear();",""] {
        for repeat in [true,false] {
            lines.push(serde_json::json!(["route",input,repeat,wire_route_gates(input.into(),repeat)]));
        }
    }
    for (remove,replace) in [
        (vec![(3,4),(0,0),(1,3),(2,5)],vec![]),
        (vec![(1,3),(2,5)],vec![(1,4,"x".to_string())]),
        (vec![(3,7)],vec![(3,5,"drop".into()),(0,1,"begin".into())]),
        (vec![],vec![(2,2,"plus".into()),(2,3,"first".into()),(2,3,"second".into())]),
        (vec![(1,1),(4,2)],vec![]),
    ] {
        let src="abcdefghé";
        let result=apply_edits(src,remove.clone(),replace.clone());
        lines.push(serde_json::json!(["edits",src,remove,replace,result]));
    }
    let plan=contract::compile("component App:\n  resource x = compute(1) as shape number\n  view:\n    text x.toString()\n").unwrap();
    let mut view=Plan::new(&plan);
    for (path,local) in [("",false),("assets/app.0123456789ab.mjs",false),("assets/app.0123456789ab.mjs",true)] {
        view.facts.app_module.asset_path=path.into();
        view.facts.app_module.local_imports=local;
        lines.push(serde_json::json!(["runtime",path,local,runtime(&view)]));
        for delivery in [true,false] {
            for text in ["function gates(){forced.clear();}function release(){putBack(saved);putBack(saved);}","function release(){","", "function release(){function release(){"] {
                lines.push(serde_json::json!(["wire",text,!path.is_empty(),delivery,wire(&view,text.into(),delivery)]));
            }
        }
    }
    for name in FORBIDDEN_GLOBALS.iter().copied().chain(["random","fetching","date","Math","Array",""]) {
        lines.push(serde_json::json!(["global",name,FORBIDDEN_GLOBALS.contains(&name)]));
    }
    for name in ["constructor","__proto__","prototype","__defineGetter__","__defineSetter__","__lookupGetter__","__lookupSetter__","random","__proto",""] {
        lines.push(serde_json::json!(["prop",name,is_forbidden_prop_name(name)]));
    }
    let mut output=String::new();
    for row in lines {output+=&row.to_string();output.push('\n');}
    std::fs::write(std::path::PathBuf::from(std::env::var("WEB_OUTPUT").unwrap()).with_file_name("esm.jsonl"),output).unwrap();
}
