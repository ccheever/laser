#[test]
fn receipt_contract() {
    use serde_json::json;
    let mut rows = Vec::new();
    for (command, tools, budget, parts) in [
        ("", "", 0u64, vec![]),
        ("test -s leaf/src/lib.rs", "tools", 1000, vec!["leaf/src/lib.rs", "data/leaf.txt"]),
        ("cargo test -p app", "x\0y", u64::MAX, vec!["", "a", "🦀"]),
        ("x","a",9,vec!["b","c"]),
        ("x","a",10,vec!["bc"]),
    ] {
        let parts: Vec<_> = parts.into_iter().map(String::from).collect();
        let budget_text=budget.to_string();
        let key=Key {
            hash:key_hash(command,tools,&budget_text,&parts),
            gate_version:component(GATE_VERSION),
            command:component(command),tools:component(tools),
            budget:component(&budget_text),inputs:digest(parts.iter().map(|s|s.as_bytes())),
        };
        rows.push(json!(["key",command,tools,budget,parts,key]));
    }
    let mut unit = Unit::default();
    unit.id="u".into();
    let k = |bits:u32| {
        let field=|i:u32| if bits & (1u32<<i) == 0 {"a".into()} else {"b".into()};
        Key {hash:bits.to_string(),gate_version:field(0),command:field(1),tools:field(2),budget:field(3),inputs:field(4)}
    };
    let mut cases: Vec<Vec<(&str,u32)>> = (0..32).map(|bits|vec![("u",bits)]).collect();
    cases.extend([vec![],vec![("a",2)],vec![("a",1),("u",2)],vec![("a",1),("b",4)],vec![("a",1),("b",4),("u",10)]]);
    for pairs in cases {
        let q=Qualification{base:String::new(),tree:String::new(),keys:pairs.iter().map(|&(id,bits)|(id.to_string(),k(bits))).collect(),tools:Default::default(),processor_misses:vec![]};
        let v=rerun(Some(&q),&unit,&k(0),&["rustc".into()]);
        let selected=q.keys.values().position(|key| Some(key)==v.qualified.as_ref()).map(|i|i+1).unwrap_or(0);
        let old=v.qualified.as_ref();
        let changed=old.map(|p|k(0).differences(p));
        rows.push(json!(["lookup",pairs,selected,v.reason,v.changed_tools,changed,k(0).inputs_changed(old)]));
    }
    for (a,b) in [("",""),("a",""),("","b"),("abc","abd"),("aab","baa"),("1234","1234")] {
        let make=|s:&str|->ToolDigests{s.chars().enumerate().map(|(i,c)|(c.to_string(),i.to_string())).collect()};
        let old=make(a);
        let new=make(b);
        rows.push(json!(["tools",old,new,changed_tools(&old,&new)]));
    }
    for (cache,revision) in [("",""),("/","a"),("cache","rev"),("cache/","b"),("cache//","/absolute"),("c","🦀/x")] {
        rows.push(json!(["path",cache,revision,qualification_path(Path::new(cache),revision)]));
    }
    let data = serde_json::to_vec(&rows).unwrap();
    if let Ok(dest) = std::env::var("LO_CONTRACT") {
        std::fs::write(dest,data).unwrap();
    } else {
        assert_eq!(rows,serde_json::from_slice::<Vec<serde_json::Value>>(include_bytes!("contract.json")).unwrap());
    }
}
