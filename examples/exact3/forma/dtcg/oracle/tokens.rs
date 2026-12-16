pub(crate) fn field(b:&mut Vec<u8>,s:&str)->u32 {
    let pos=b.len() as u32;
    u(b,s.len() as u32);
    b.extend(s.as_bytes());
    pos
}

pub(crate) fn definition(b:&mut Vec<u8>,d:&crate::import::dtcg::Def) {
    let at=b.len();
    b.resize(at+24,0);
    let file=field(b,&d.file);
    let path=field(b,&d.path);
    let ty=d.ty.as_ref().map(|t|field(b,t)).unwrap_or(0);
    let value=b.len() as u32;
    json_wire(&d.value,b);
    let refused=d.refused.as_ref().map(|s|field(b,s)).unwrap_or(0);
    for (word,v) in [b.len() as u32,file,path,ty,value,refused].into_iter().enumerate(){
        b[at+4*word..at+4*word+4].copy_from_slice(&v.to_le_bytes());
    }
}

fn collected(file:&str,raw:&str) {
    let tree:Value=serde_json::from_str(raw).unwrap();
    let run=|limit|crate::budget::measured(limit,||crate::import::dtcg::tokens(file,&tree));
    let (_,cost)=run(500000);
    let mut limits=vec![0,1,cost.saturating_sub(1),cost,500000];
    limits.sort();
    limits.dedup();
    for limit in limits {
        let (answer,spent)=run(limit);
        let mut reply=Vec::new();
        match answer {
            Ok(defs)=>{u(&mut reply,0);for d in defs {definition(&mut reply,&d);}}
            Err(why)=>{u(&mut reply,1);reply.extend(why.as_bytes());}
        }
        reply.extend(spent.to_le_bytes());
        let mut f=limit.to_le_bytes().to_vec();
        f.extend(file.as_bytes());
        bytes(8,raw,&f,&reply);
    }
}

fn token_inputs(){
    for raw in [
        r##"{"type":true,"value":0}"##,
        r##"{"$type":"color","a":{"type":1,"value":2},"b":{"type":false,"c":{"$value":true}}}"##,
        r##"null"##,r##"{}"##,r##"[]"##,r##"{"value":2}"##,
        r##"{"$value":null,"value":42,"type":"number"}"##,
        r##"{"$ref":"#/missing","type":"number","value":"red"}"##,
        r##"{"$ref":"#/missing","$value":true,"$type":"boolean"}"##,
        r##"{"$type":"color","$skip":{"$value":1},"$root":{"$value":"#fff"},"a.b":{"value":"#123"},"b":{"$ref":"#/$root"},"c":null}"##,
        r##"{"type":"number","foo":{"type":"legacy","$value":1},"bar":{"value":null},"z":{"type":"type","value":{"x":true}}}"##,
        r##"{"a":{"$type":"number","value":[1,-1,0.1,null,{"z":true}]},"b":{"$type":"color","$ref":"#/a/$value"},"x":{"$ref":"#/a","$value":2}}"##,
        r##"{"a":{"$type":"a","x":{"$root":{"$value":null}}},"b":{"$ref":"#/a"},"c":{"$extends":"{a}","$type":"c"}}"##,
        r##"{"":{"":{"$value":false}},"$description":"hi","🌺":{"$type":"","$value":"{a}"}}"##,
        r##"{"a":{"$value":"x","$extensions":{"studio.tokens":{"modify":false}}},"b":{"value":1,"$extensions":{"studio.tokens":{"modify":null}}}}"##,
        r##"{"a":{"$ref":"{b}","$extensions":{"studio.tokens":{"modify":{}}}},"b":{"$ref":"{a}"}}"##,
        r##"{"x":{"$type":0,"type":"number","value":4},"y":{"$type":"a","type":"b","value":1},"z":{"$ref":true,"value":1}}"##,
        r##"{"a":{"$value":1},"b":{"$extends":"{gone}"}}"##,
        r##"{"a":{"$ref":"#"},"b":{"$value":0}}"##,
        r##"{"a":{"$extends":"#/a"}}"##,
    ] {collected("doc/青 tokens.json",raw);}
    for n in [64,65] {
        let nest=|leaf:&str|format!("{}{}{}",r#"{"k":"#.repeat(n),leaf,"}".repeat(n));
        collected("deep",&nest(r#"{"$value":1}"#));
        collected("flat",&nest("1"));
    }
}
