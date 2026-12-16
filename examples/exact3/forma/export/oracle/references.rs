fn u(out:&mut Vec<u8>,n:u32){out.extend(n.to_le_bytes())}
// wire
fn contexts(doc:&serde_json::Value)->Vec<u8>{
    let mut out=vec![];
    if let Some(map)=crate::export::sample_map(doc){
        word(&mut out,1);
        for (name,modes,dark) in map {
            field(&mut out,name.as_bytes());
            let mut pair=vec![];
            word(&mut pair,1+usize::from(dark));
            for (a,b) in modes {field(&mut pair,a.as_bytes());field(&mut pair,b.as_bytes())}
            field(&mut out,&pair);
        }
    } else {word(&mut out,0)}
    out
}
fn tokens(doc:&serde_json::Value,limit:u32)->Vec<u8>{
    let (r,used)=crate::budget::measured(limit.into(),||crate::export::sample_tokens(doc));
    let mut out=vec![];
    match r{
        Ok(map)=>{
            word(&mut out,0);
            for (name,all) in map {
                field(&mut out,name.as_bytes());
                let at=out.len();word(&mut out,0);
                for (key,val) in all {field(&mut out,key.as_bytes());json_wire(&val,&mut out)}
                let n=out.len() as u32;out[at..at+4].copy_from_slice(&n.to_le_bytes());
            }
        }
        Err(e)=>{word(&mut out,1);out.extend(e.as_bytes())}
    }
    out.extend(used.to_le_bytes());out
}
fn references(){
    use serde_json::json;
    let h=json!({"export":"forma-dtcg/1","digest":"abc","axes":[{"name":"z"},{"name":"a"},{"name":"z"}],
        "contexts":{"night":{"scheme":"dark","modes":{"a":"xx","other":false,"z":"😀"}},"day":{}}});
    let mut doc=json!({"sets":{"exact":{"sources":[{"$extensions":{"exact":h}}]}},
        "modifiers":{"mode":{"contexts":{"night":[],"day":[],"extra":[]}}}});
    let mut docs=vec![json!(null),json!({}),doc.clone()];
    doc["modifiers"]["mode"]["contexts"]=json!({"night":[]}); docs.push(doc.clone());
    for h in [json!({"export":"forma-dtcg/1"}),json!({"export":"forma-dtcg/1","digest":"","contexts":{}}),json!({"export":"forma-dtcg/2"})] {
        doc["sets"]["exact"]["sources"][0]["$extensions"]["exact"]=h;docs.push(doc.clone())
    }
    let mut stripped=json!({"resolutionOrder":[{"$ref":"#/sets/exact"},false,{"$ref":"#/modifiers/mode"}],
        "modifiers":{"mode":{"contexts":{"light":[],"z=a, dark":[]}}}});
    docs.push(stripped.clone());
    for order in [json!([]),json!([{"$ref":"#/sets/exact"}]),json!([{"$ref":"bad"},{"$ref":"#/modifiers/mode"}]),json!([{"$ref":"#/sets/exact"},{"$ref":"bad"}]),json!([{"$ref":"#/sets/exact"},{"$ref":"#/modifiers/mode"},{"$ref":"x"}])] {
        let mut b=stripped.clone();b["resolutionOrder"]=order;docs.push(b);
    }
    stripped["modifiers"]["more"]=json!({});docs.push(stripped.clone());
    stripped["modifiers"]=json!({"a":{},"mode":{"contexts":{}}});docs.push(stripped.clone());
    stripped["modifiers"]=json!({"mode":{"contexts":{"light":[],"other":[]}}});docs.push(stripped);
    let mut malformed=doc.clone();
    malformed["sets"]["exact"]["sources"][0]["$extensions"]["exact"]=json!({"export":"forma-dtcg/1","digest":true,"contexts":{"night":{"modes":{"z":12}}}});
    docs.push(malformed.clone());
    malformed["modifiers"]["mode"]["contexts"]=json!([]);
    docs.push(malformed);
    docs.push(json!({"sets":{"exact":{"sources":[{"$extensions":{"exact":{"export":"forma-dtcg/1","contexts":[]}}}]}},"modifiers":{"mode":{"contexts":{}}}}));
    for doc in docs{
        let s=doc.to_string();
        let mut out=vec![];
        if let Some(d)=crate::export::digest(&s){word(&mut out,1);field(&mut out,d.as_bytes())}else{word(&mut out,0)}
        record(1,s.as_bytes(),&[],&out);
        record(2,s.as_bytes(),&[],&contexts(&doc));
    }
    for r in ["#", "#/sets/a~1b~0/0", "#/sets/a~1b~0/00", "#/sets/set", "#/sets/cycle", "#/sets/set ", " #", "", "other", "#x", "#xsets/set", "#/sets/empty"]{
        let tree=json!({"$root":{"$value":false},"": {"x":{"$value":1}},"$description":{},"a":{"$root":{"$value":null},"b":{"$value":"β"},"$skip":{"$value":1}}});
        let d=json!({"sets":{"a/b~":[tree],"set":{"sources":[tree,{"x":{"$value":2}}]},"cycle":{"sources":[{"$ref":"#/sets/cycle"}]},"empty":{"sources":[]}},
            "modifiers":{"mode":{"contexts":{"a":null,"b":[{"$ref":r},{"$value":1}],"c":[tree,42,{"$ref":1}]}}}});
        record(3,d.to_string().as_bytes(),&50000u32.to_le_bytes(),&tokens(&d,50000))
    }
    let d=json!({"modifiers":{"mode":{"contexts":{"x":[{"a":{"$value":1}}]}}}});
    for n in [0u32,1,32,33,34,100] {record(3,d.to_string().as_bytes(),&n.to_le_bytes(),&tokens(&d,n))}
}
