#![allow(dead_code)]
extern crate contract;
use contract_syntax::{File,ModuleDecl,Span};
use serde_json::{Value,json};

use std::fs;

use serde_json::Map;
include!("object_ref.rs");
mod root {
    pub fn sdk_root() -> &'static std::path::Path { std::path::Path::new("pkg-fixture") }
}

mod declaration {
    include!("declaration_ref.rs");
    pub fn shape_input(v:&Value,at:Span)->Result<Vec<ShapeDecl>,String>{shapes(v,at)}
    pub fn images(v:&Value) -> Result<String,String> {
        images_checked(v.as_object().unwrap()).map(|_| String::new())
    }
    pub fn entry(name:&str) -> ModuleDecl {
        module(&serde_json::json!({"send":name,"answers":null}),"pkg",&Value::Null,Span::default()).unwrap()
    }
    pub fn schema_entry(entry:&Value,pkg:&str,policy:&Value,at:Span)->Result<ModuleDecl,String>{
        module(entry,pkg,policy,at)
    }
}
mod implementation {
    use serde_json::{Map,Value};
    use contract_syntax::File;
    include!("groups_ref.rs");
}
mod views {
    include!("views_ref.rs");
}

thread_local! {
    static REQUESTS:std::cell::RefCell<Vec<Value>>=const {std::cell::RefCell::new(Vec::new())};
}
fn module(entry:&Value,pkg:&str,policy:&Value,at:Span)->Result<ModuleDecl,String>{
    REQUESTS.with_borrow_mut(|q|q.push(entry.clone()));
    declaration::schema_entry(entry,pkg,policy,at)
}
#[path="schema_ref.rs"]
mod schema;
enum Origin { Pinned(String), Other }
include!("identity.rs");

fn answer(op:u32,src:&str,arg:&str)->Result<String,String> {
    let v:Value=serde_json::from_str(src).unwrap_or_default();
    let dir=root::sdk_root();
    match op {
        0=>declaration::agent_words(&v),
        1=>declaration::images(&v),
        2=>{
            fs::write(dir.join("package.json"),src).unwrap();
            Ok(json!(views::dependencies(dir)).to_string())
        }
        3=>{
            fs::write(dir.join("packages/pkg/exact.json"),src).unwrap();
            Ok(views::standard_with(arg).is_some().to_string())
        }
        4=>Ok(json!(implementation::group_members(&v,arg)).to_string()),
        5=>{
            let names:Vec<String>=serde_json::from_str(arg).unwrap();
            let file=File { modules:names.iter().map(|s|declaration::entry(s)).collect(),..Default::default() };
            implementation::groups(&v,&file).map(|_|String::new())
        }
        6=>{
            REQUESTS.with_borrow_mut(|q|q.clear());
            let mut file=File::default();
            schema::read(&v,arg,Span::default(),&mut file)?;
            let inputs=REQUESTS.take();
            assert_eq!(inputs.len(),file.modules.len());
            Ok(Value::Array(inputs.iter().zip(file.modules).map(|(entry,m)|
                json!([entry,m.extension,m.request])).collect()).to_string())
        }
        7=>Ok(views::extension(v.as_str().unwrap())),
        8=>identity(&v[0],v[1].as_str(),if v[2]==true {Origin::Pinned(String::new())}else{Origin::Other}),
        9=>{
            let mut deps=json!({"b":"*"});
            if !v[1].is_null(){deps["a"]="*".into();}
            fs::write(dir.join("package.json"),json!({"dependencies":deps}).to_string()).unwrap();
            let found=views::declared_with(dir,|name| {
                let package=if name=="a" {&v[1]} else {&v[2]};
                Some((dir.join("absent"),json!({"kind":"interface","name":package,"views":{(v[0].as_str().unwrap()):{"displayed":name=="b"}}})))
            }).map_err(|e| {assert_eq!(e.id,"bake-view-twice");e.message})?;
            Ok(if found.values().next().unwrap().displayed {"insert"} else {"keep"}.to_owned())
        }
        _=>unreachable!()
    }
}

fn emit(op:u32,src:&str,arg:&str) {
    let (status,text)=match std::panic::catch_unwind(||answer(op,src,arg)) {
        Ok(Ok(s))=>(0,s),Ok(Err(e))=>(1,e),
        Err(p)=>{
            let reason=p.downcast_ref::<String>().map(String::as_str)
                .or_else(||p.downcast_ref::<&str>().copied()).unwrap();
            assert_eq!(op,5);
            assert_eq!(reason,"no entry found for key");
            (2,reason.to_owned())
        }
    };
    println!("{}",json!([op,src,arg,status,text]));
}

mod placed;
mod providers;
mod shapes;
mod resolve { pub(crate) use super::views::export; }
use contract::plan_digest;
fn main() {
    if std::env::args().nth(1).as_deref()==Some("shapes"){return shapes::cases()}
    if std::env::args().nth(1).as_deref()==Some("providers"){return providers::cases()}
    if std::env::args().nth(1).is_some() {return placed::cases()}
    std::panic::set_hook(Box::new(|_|{}));
    fs::create_dir_all(root::sdk_root().join("packages/pkg")).unwrap();
    for input in [json!(null),json!({}),json!([2,1.5,true,null]),json!("x"),
                  json!({"bad":false}),json!({"bad":null}),json!({"bad":{}})] {
        emit(0,&input.to_string(),"");
    }
    for t in ["","handler","number","strings-key","string","bool","unit","surface","bytes",
              "string|bytes","shape-name","handle<x>","handle<>","color","A0","Bad!","low",
              "enum<a|b>","enum< a | b >","enum<>","enum<a|>","enum<|b>","enum< |a>",
              "enum<a||b>","json<bytes>","json<enum<>>","json<A[]>","json<>","option<>",
              "option<json<string>[]>"," option< bool[] > []","\u{2003}MyShape\u{2003}","x[]"] {
        emit(0,&json!({"z":t,"α":"number"}).to_string(),"");
    }
    for scheme in ["app","doc","symbol","data","http","https","blob","file","asset","app0",
                   "a","z","a-z","A","\x60","{","az0","az9","a:","a/","0a","-x","a_","","é"] {
        emit(1,&json!({"scheme":scheme,"grants":["one"]}).to_string(),"");
    }
    for fields in [json!({}),json!({"grants":[]}),json!({"grants":{}}),json!({"grants":[1]}),
                   json!({"grants":["a"],"permission":null}),json!({"grants":["a"],"owned":[]}),
                   json!({"grants":["a"],"owned":{"x":1}}),json!({"grants":["a"],"permission":"x","owned":{"w":"b"}})] {
        let mut v=fields;
        v["scheme"]="foo".into();
        emit(1,&v.to_string(),"");
    }
    for s in ["{","{}","null",r#"{"dependencies":[]}"#,r#"{"dependencies":{"z":1,"a":0,"z":2,"c":null}}"#,
              r#"{"dependencies":{"\u0061":null,"a":true},"devDependencies":{"b":"1"}}"#] {
        emit(2,s,"");
    }
    for s in ["{","{}",
              r#"{"kind":"interface","views":{"x-y":null}}"#,
              r#"{"kind":"implementation","views":{"x-y":{}}}"#,
              r#"{"kind":"interface","views":["x-y"]}"#,
              r#"{"kind":"interface","views":{"x":{}}}"#] {emit(3,s,"x-y")}
    for members in [json!([]),json!(false),json!({"z":"b","a":"a"}),json!(["a","b","a"]),
                    json!(["no"]),json!(["a",null]),json!({"first":{"over":"a","field":"f"}}),
                    json!({"first":{"over":"a"}}),json!({"n":1}),json!({"missing":{}}),json!({"x":{"over":"not-declared"}}),json!({"bad":"other"}),
                    json!([{"over":"a","field":"x"}]),json!({"alias":{"over":"x","field":"f"}})] {
        let s=json!({"groups":{"g":members}}).to_string();
        emit(4,&s,"g"); emit(5,&s,r#"["a","b"]"#);
    }
    for s in ["{}",r#"{"schemaVersion":1.0}"#,r#"{"schemaVersion":2}"#,r#"{"schemaVersion":1}"#,
              r#"{"schemaVersion":1,"name":"local/p"}"#,
              r#"{"schemaVersion":1,"name":"local/p","operations":[{}]}"#,
              r#"{"schemaVersion":1,"name":"local/p","operations":[{"name":"f"}]}"#,
              r#"{"schemaVersion":1,"name":"local/p","operations":[{"name":"f","slice":"hi"}]}"#,
              r#"{"schemaVersion":1,"name":"local/","operations":[{"name":"f","slice":"hi"}]}"#,
              r#"{"schemaVersion":1,"name":"@exact/ui","shapes":{},"operations":[{"name":"f","slice":"α","options":{"n":"number"},"answers":"bool"},{"name":"g","slice":"s"}]}"#] {
        emit(6,s,"0123");
    }
    for (name,selected,pinned) in [
        ("other",None,false),("@exact/",None,false),("@exact/a",Some("@exact/a"),false),
        ("@exact/a",Some("@exact/b"),true),("local/x",Some("local/x"),true),
        ("local/x",Some("local/x"),false),("local/",Some("local/"),true),
        ("@exact/a",Some("x\n\t\u{0085}"),false),("local",Some("a"),false),
    ] {
        for kind in ["module-schema","interface","implementation"] {
            emit(8,&json!([{"name":name,"kind":kind},selected,pinned]).to_string(),"");
        }
    }
    for old in [Value::Null,json!("book"),json!("other")] {
        emit(9,&json!(["book-card",old,"book"]).to_string(),"");
    }
    for name in ["pkg","@a/p","a/b/c","","/","thing/","á/b"] {emit(7,&json!(name).to_string(),"")}
}
