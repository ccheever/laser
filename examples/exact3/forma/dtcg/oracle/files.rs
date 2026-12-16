fn file_list(files:&[(&str,&str)])->Vec<u8>{
    let mut b=vec![];
    u(&mut b,files.len() as u32);
    for (name,raw) in files {
        field(&mut b,name);
        field(&mut b,raw);
    }
    b
}

fn resolved(files:&[(&str,&str)]) {
    let s=file_list(files);
    let run=|limit|crate::budget::measured(limit,||crate::import::dtcg::sample_deref(files));
    let (_,cost)=run(1000000);
    let mut limits=vec![0,1,2,cost.saturating_sub(1),cost,1000000];
    limits.sort();
    limits.dedup();
    for limit in limits {
        let (answer,spent)=run(limit);
        let mut b=vec![];
        match answer {
            Ok((name,v))=>{u(&mut b,0);field(&mut b,&name);json_wire(&v,&mut b);}
            Err(why)=>{u(&mut b,1);b.extend(why.as_bytes());}
        }
        b.extend(spent.to_le_bytes());
        wire(15,&s,&limit.to_le_bytes(),&b);
    }
}

fn file_inputs(){
    let target=r##"{"object":{"a":1,"b":{"x":1,"y":2},"z":false},"array":[0,1,"yes"],"a/b":{"~what":null},"space ":2,"other":{"$ref":"sub/c#/x","n":"v"},"chain":{"$ref":"#"}} "##;
    for raw in [
        r##"{}"##,r##"null"##,r##"{"$ref":true}"##,r##"{"$ref":""}"##,r##"{"$ref":"#"}"##,
        r##"{"$ref":"#/missing"}"##,r##"{"$ref":"#/a","a":{"z":0},"b":"ok"}"##,
        r##"{"$ref":"./b#/object","b":{"x":3},"a":0,"v":"foo"}"##,
        r##"{"$ref":"b#/object","$extends":"foo","!":"a","zz":null}"##,
        r##"{"$ref":"b#/object","sources":[]}"##,r##"{"$ref":"b#/array/0","sources":[1]}"##,
        r##"{"$ref":"b#/array/00"}"##,r##"{"$ref":"b#/array/2"}"##,r##"{"$ref":"b#/array/3"}"##,
        r##"{"$ref":"b#/a~1b/~0what"}"##,r##"{"$ref":"b#/space "}"##,r##"{"$ref":"b#/space"}"##,
        r##"{"$ref":"b#"}"##,r##"{"$ref":"b"}"##,r##"{"$ref":"b#/other","n":"new"}"##,
        r##"{"$ref":"b#/other","n":false,"sources":[{}]}"##,r##"{"$ref":"b#bad"}"##,
        r##"{"$ref":"nonexistent"}"##,r##"{"$ref":"../../external.json"}"##,
        r##"{"$ref":"../base"}"##,r##"{"$ref":"../base#/tok"}"##,
    ] {
        resolved(&[("src/a",raw),("src/b",target),("base",r#"{"tok":4}"#),
                   ("src/sub/c",r#"{"x":{"l":false,"n":"old"}}"#),("src/b","null")]);
    }
    resolved(&[("a","{}"),("bad.json","{broken")]);
    resolved(&[("first","["),("also","[")]);
    for n in [15,16,17] {
        let mut chain=Vec::new();
        for i in 0..n {chain.push((i.to_string(),serde_json::json!({"$ref":(i+1).to_string()}).to_string()));}
        chain.push((n.to_string(),"42".to_string()));
        resolved(&chain.iter().map(|(k,v)|(k.as_str(),v.as_str())).collect::<Vec<_>>());
    }
}
