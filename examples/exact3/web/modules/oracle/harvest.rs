// Link the pinned library. The message compiler is private, so import that
// source unchanged with only the world delivery table projected out of Facts.
use exact_plan::{FieldsRange, FieldsRow, StrId, TypeKind, TypesId, TypesRow};
use exact_static_web::{sanitize, witness};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use url::Url;

struct Delivery { messages: BTreeMap<String, Value> }
struct Worlds { bundles: BTreeMap<String, Delivery> }
struct Facts { worlds: Worlds }
struct Plan { facts: Facts, plan: exact_plan::Plan }
impl std::ops::Deref for Plan {
    type Target = exact_plan::Plan;
    fn deref(&self) -> &Self::Target { &self.plan }
}
mod resource {
    use super::sanitize;
    include!("quote.rs");
}
mod message;
include!("origin.rs");
include!("select.rs");

fn program(doc: &Value) -> Plan {
    let bundles = doc.as_object().unwrap().iter().map(|(k,v)| {
        (k.clone(),Delivery { messages: serde_json::from_value(v.clone()).unwrap() })
    }).collect();
    let mut plan = exact_plan::Plan::default();
    for (index, (name, ty)) in [("x",0),("label",2),("nested",4),("payload",6),("<k",1)].iter().enumerate() {
        plan.strings.push(*name);
        plan.fields.push(FieldsRow{name:StrId(index as u32),ty:TypesId(*ty)});
    }
    use TypeKind::*;
    for (kind, elem, start, len) in [
        (Number,None,0,0),(Bool,None,0,0),(String,None,0,0),(Unit,None,0,0),
        (Option,Some(0),0,0),(List,Some(0),0,0),(Record,None,0,3),
        (List,Some(6),0,0),(Record,None,3,2),(Option,Some(4),0,0),
        (Option,None,0,0),(List,None,0,0),(Record,None,0,0),
        (List,Some(5),0,0),(Record,None,0,1),(Record,None,1,1),
    ] {
        plan.types.push(TypesRow { kind, elem:elem.map(TypesId), fields:FieldsRange{start,len}, name:StrId(0) });
    }
    Plan{facts:Facts{worlds:Worlds{bundles}},plan}
}

fn send(args: Vec<String>, doc: Value) {
    let plan = program(&doc);
    let result = message::send(&plan,&args);
    println!("{}",json!({"op":"send","args":args,"doc":doc.to_string(),"ok":result.is_ok(),"answer":result.unwrap_or_else(|e| e)}));
}

fn main() {
    let plan=program(&json!({}));
    let types:Vec<u32>=plan.types.iter().flat_map(|r| [r.kind as u32,r.elem.map_or(u32::MAX, |e|e.0),r.fields.start,r.fields.len,0]).collect();
    let fields:Vec<_>=plan.fields.iter().map(|f| (plan.str(f.name),f.ty.0)).collect();
    println!("{}",json!({"op":"types","types":types,"fields":fields}));
    let row=json!({"record":[["nested",{"option":"U64"}],["label",{"str":3}],["x","I16"]]});
    let data = |id:&str| vec!["\"w\"".into(),"\"go\"".into(),"make(x)".into(),id.to_string()];
    for (ty,shape) in [
        (0,json!("F16")), (1,json!("Bool")), (1,json!("U32")), (2,json!("Str")),
        (2,json!({"str":0})),(2,json!({"str":-1})), (3,json!(null)),
        (4,json!({"option":"I64"})),(4,json!("U64")), (5,json!({"seq":"F32"})),
        (5,json!({"array":[3,"U64"]})),(5,json!({"array":[3]})),
        (6,row.clone()),(6,json!({"record":[]})),(6,json!(false)),(7,json!({"seq":row})),
        (8,json!({"record":[["<k","Bool"],["payload",row]]})),
        (8,json!({"record":[["<k","Bool"],["payload",{"record":[["nested",{"option":"Str"}],["label","Str"],["x","U8"]]}]]})),
        (9,json!(null)),(10,json!(0)),(11,json!({"seq":"U8"})),(11,json!("Str")),
        (12,json!({"record":[]})),(13,json!({"seq":{"seq":"U16"}})),
        (14,json!({"record":[["y","U8"]]})), (14,json!({"record":[["x"]]})),
        (15,json!({"record":[["label","Bool"]]})),(16,json!("U8"))
    ] {
        send(data(&ty.to_string()),json!({"w":{"go":shape}}));
    }
    for tag in ["U8","I8","U16","I16","U32","I32","F32","F64","I64","U64","U128","Bool"] {
        let mut args=data("+0");
        args.push("req".into());
        send(args,json!({"w":{"go":tag}}));
    }
    let doc=json!({"w":{"go":"U8"}});
    send(vec![],doc.clone());
    send(data("0"),json!({}));
    send(data("0"),json!({"w":{}}));
    for id in ["","-1","++0","0 ","4294967295","4294967296","01"] {
        send(data(id),doc.clone());
    }
    for (i,s) in [(0,"w"),(1,"false"),(1,"\"go\" "), (0," \"\\u0077\""),(1,"\"go\"x")] {
        let mut args=data("0");
        args[i]=s.into();
        send(args,doc.clone());
    }
    let mut args=data("0");
    args.extend(["a".into(),"b".into()]);
    send(args,doc);
    for source in ["", "http://localhost:80", "http://LOCALHOST:09/x", "http://127.1", "http://127.0.0.1:8000/a",
                   "http://0177.1", "https://0x7f000001", "http://127.0.0.255:65535", "http://128.0.0.1",
                   "http://[::1]", "https://domain.test:443/path", "HTTPS://EXAMPLE.ORG:0444?x",
                   "https://127.0.0.256", "https://foo.13", "https://a.b.", "https://a..b", "http://localhost:65536",
                   "https://foo_bar", "ftp://localhost", "https://u:p@host", "https://@host", "https://a-1.com",
                   "https://12345", "https://0", "https://4294967296", "https://0xffffffff", "https://0.0.0.0.0"] {
        println!("{}",json!({"op":"origin","source":source,"answer":url_origin(source)}));
    }
    for local in [false,true] {
        let mut answer=select_template(include_str!("modules.js"),"local",local);
        if local { answer.insert_str(0,&format!("{}\n",sanitize::href_runtime_js(&[]))); }
        println!("{}",json!({"op":"host","local":local,"answer":answer}));
    }
    for cursor in [false,true] {
        let src=select_template(include_str!("world.js"),"bundle",false);
        let answer:String=select_template(&src,"cursor",cursor).lines().map(str::trim).collect();
        println!("{}",json!({"op":"world","cursor":cursor,"answer":answer}));
    }
    println!("{}",json!({"op":"asset","answer":include_str!("preview.js")}));
    let files=BTreeMap::from([("embed.mjs".to_string(),b"export { mount } from './chunks/game.mjs'".to_vec()),
        ("chunks/game.mjs".to_string(),b"first".to_vec()),("bridge.json".to_string(),br#"{"files":["embed.mjs","chunks/game.mjs","bridge.json"]}"#.to_vec())]);
    println!("{}",json!({"op":"digest","files":files,"answer":witness::canonical_artifact_digest(&files)}));
}
