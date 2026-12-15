pub fn capture(root:&Path) {
    std::fs::create_dir_all(root).unwrap();
    let item=json!({"itemId":"pen","type":"product","title":"Pencil","price":{"currency":"USD","value":"0.99"}});
    let mut items=vec![json!([]),json!({}),json!([null]),json!([item]),json!([item,item])];
    for (key,value) in [("itemId",json!("")),("title",json!(1)),("type",json!("group")),("price",json!(null)),("price",json!({"currency":"USD"})),("price",json!({"value":""}))] {
        let mut bad=item.clone();
        bad[key]=value;
        items.push(json!([bad]));
    }
    let mut second=item.clone();
    second["type"]=json!("subscription");
    second["itemId"]=json!("pÉn");
    items.push(json!([item,second]));
    for doc in items {
        let text=doc.to_string();
        std::fs::write(root.join("items.json"),&text).unwrap();
        let result=catalog(root,&json!("items.json"));
        let error=result.as_ref().err().cloned().unwrap_or_default();
        let answer=match result {
            Ok(v)=>{assert_eq!(v,doc);0},
            Err(msg) if msg.ends_with("is a list of ItemDetails")=>-2,
            Err(msg)=>{
                let bad=msg.split("; `").nth(1).unwrap().strip_suffix("` does not").unwrap();
                text.rfind(bad).unwrap() as i64
            }
        };
        println!("{}",json!(["catalog",text,answer,error]));
    }
    std::fs::remove_dir_all(root).unwrap();
    let src=include_str!("tools.contract");
    for (name,face) in [
        ("missing",json!({})),("listCount",json!({})),("addNote",json!({"doors":[null,"web","apple","web",42]})),
        ("listCount",json!({"doors":[]})),("listCount",json!({"doors":["other"]})),
        ("purgeNote",json!({})),("purgeNote",json!({"doors":["android"]})),
        ("purgeNote",json!({"doors":["web","x"]})),("purgeNote",json!({"doors":["apple"]})),
        ("addNote",json!({"parameters":{"title":{"entity":"Book"}}})),
        ("addNote",json!({"parameters":{"title":{"entity":"Missing"}}})),
        ("addNote",json!({"parameters":{"title":{"type":"integer"}}})),
        ("addNote",json!({"parameters":{"stray":{}}})),
        ("renameNote",json!({"parameters":{"title":{"entity":"Book"},"id":{}}})),
    ] {
        let mut plan=contract::compile(src).unwrap();
        let index=plan.tools.iter().position(|t|plan.str(t.name)==name);
        let sig=index.map(|i|crate::faces::tool_signature(&plan,i)).unwrap_or_default();
        let kinds=json!({"Book":{}});
        let intents=json!({"entities":kinds,"tools":{name:face}});
        let got=faces(&intents,&mut plan);
        let answer=match got {
            Ok(())=>{
                let data=plan.str(plan.tools[index.unwrap()].face);
                serde_json::from_str::<Value>(data).unwrap()["doors"].to_string()
            }
            Err((id,msg))=>format!("{id}: {msg}")
        };
        println!("{}",json!(["face",name,sig["description"].as_str().unwrap_or(""),if index.is_none(){String::new()}else{sig.to_string()},face.to_string(),kinds.to_string(),answer]));
    }
}
