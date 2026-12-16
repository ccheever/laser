pub(crate) fn u(buf: &mut Vec<u8>, value: u32) { buf.extend(value.to_le_bytes()); }
// JSON tree encoder

fn expanded(raw: &str, key: &str) {
    let root: Value = serde_json::from_str(raw).unwrap();
    let map = target(&root,key).unwrap().as_object().unwrap();
    let run = |limit| crate::budget::measured(limit, ||
        crate::import::dtcg::extended(&root,map,&mut Vec::new()));
    let (_,cost) = run(500000);
    for limit in [0,1,cost-1,cost,500000] {
        let (result,spent) = run(limit);
        let mut field=limit.to_le_bytes().to_vec();
        field.extend(key.as_bytes());
        let mut reply=spent.to_le_bytes().to_vec();
        match result {
            Ok(o) => {u(&mut reply,0);json_wire(&Value::Object(o),&mut reply);}
            Err(why) => {u(&mut reply,1);reply.extend(why.as_bytes());}
        }
        bytes(7,raw,&field,&reply);
    }
}

fn groups() {
    for doc in [
        r##"{}"##,
        r##"{"$extends":12,"$ref":true,"$type":"color","a":{"$value":"#123456"}}"##,
        r##"{"$extends":"{gone}"}"##,
        r##"{"$ref":"#/missing"}"##,
        r##"{"$ref":"#"}"##,
        r##"{"$extends":"#/a","a":{"$extends":"#/a"}}"##,
        r##"{"$ref":"#/a","a":{"$ref":"#/a"}}"##,
        r##"{"$extends":"{a}","a":{"$value":true}}"##,
        r##"{"$ref":"{a}","a":{"value":"x"}}"##,
        r##"{"$extends":"{a}","a":1}"##,
    ] { expanded(doc,"#"); }
    for doc in [
        r##"{"base":{"$type":"color","accent":{"$value":"#123"},"surface":{"a":{"value":0},"b":{"value":1}}},"item":{"$extends":"{base}","surface":{"b":{"value":2},"c":{"value":3}}}}"##,
        r##"{"a":{"alpha":false,"beta":[1,-2,null,1.25],"mid":{"a":0,"d":"blue"}},"b":{"mid":{"b":1,"c":2},"omega":true},"item":{"$extends":"#/a","$ref":"#/b","beta":{"x":{}},"zz":"z"}}"##,
        r##"{"a":{"root":{"a":1}},"item":{"$extends":"{a}","root":{"$value":"z"}}}"##,
        r##"{"a":{"root":{"value":"z"}},"item":{"$extends":"#/a","root":{"nested":{"yes":true}}}}"##,
        r##"{"a":{"$extends":"{b}","ink":{"$value":"dark"}},"b":{"$type":"color","ink":{"$value":"light"}},"item":{"$extends":"{a}","$ref":"{b}"}}"##,
        r##"{"item":{"$extends":"#/parent","hello":"🌸"},"parent":{"":"abc","🌳":{"$type":"family"}}}"##,
    ] { expanded(doc,"{item}"); }
    let mut chain = serde_json::Map::new();
    for i in 0..67 {
        chain.insert(i.to_string(),serde_json::json!({"$extends":format!("#/{}",i+1)}));
    }
    expanded(&Value::Object(chain).to_string(),"#/0");
}
