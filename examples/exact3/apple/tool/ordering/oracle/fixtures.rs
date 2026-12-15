use exact_apple_tool::Result;
use serde_json::json;
include!("publication.in");
include!("wire.in");
mod ceiling {
    include!("../tests/plan_bytes.rs");
    pub fn harvest(){
        let ledger:BTreeMap<String,Ledger>=toml::from_str(include_str!("../../ledger.toml")).unwrap();
        let src=fs::read_to_string(root().join("apps/notes/app.contract")).unwrap();
        let seeded=src.replacen("text \"Save","text \"Save!",1);
        let old=plan_bytes("notes",None).unwrap();
        for (i,(app,limit,input)) in [
            ("hello",ledger["hello"][PLAN_RESOURCE],None),
            ("notes",ledger["notes"][PLAN_RESOURCE],None),
            ("notes",old+1,None),("notes",old,Some(&seeded[..])),("notes",old,None)
        ].into_iter().enumerate(){
            let path=root().join(format!("apps/{app}/app.contract"));
            let (plan,_)=match input {
                Some(text)=>contract::compile_path_source_mapped(&path,text),
                None=>contract::compile_path_mapped(&path),
            }.unwrap();
            let bytes=plan.encode();
            let answer=check_plan(app,limit,input);
            let error=answer.err().unwrap_or_default();
            println!("pub fn test_device_{i}() -> bool:\n\treturn at_ordering_ceiling(app: b\"{app}\", limit: {limit}, plan: {}, error: {})",super::lit(&bytes),super::lit(error.as_bytes()));
        }
    }
}
fn lit(data:&[u8])->String{
    format!("b\"{}\"",data.iter().map(|b|format!("\\x{b:02x}")).collect::<String>())
}
fn main(){
    ceiling::harvest();
    let css=exact_schema::text::FontVariations::from_axes(&[(u32::from_be_bytes(*b"wght"),650.0)]).css();
    let features=exact_schema::text::FontFeatures::default().css();
    println!("pub fn test_schema_styles() -> bool:\n\treturn at_ordering_styles(css: {}, features: {})",lit(css.as_bytes()),lit(features.as_bytes()));
    for (i,(id,refresh,multiple,json)) in [
        ("org.exact.hello",false,false,json!({})),
        ("org.exact.plant-life",true,false,json!({})),
        ("org.exact.notes",false,true,json!({})),
        ("org.exact.hello",false,false,json!({"open_url":{"schemes":["vscode"]}})),
        ("org.exact.hello",false,false,json!({"host":{"ios":{"urlSchemes":["pocketlab-exact","EXACT3","exact3-hello","Pocketlab-Exact","lab.v2"]}}}))
    ].into_iter().enumerate(){
        let manifest=contract::Manifest{json,..Default::default()};
        let opts=plist_options(id,"Hello",false,refresh,multiple,vec![],&manifest);
        let (data,flags)=info(&opts);
        let rendered=exact_apple_stamp::plist::render_info_plist(&opts);
        println!("pub fn test_plist_{i}() -> bool:\n\treturn at_ordering_plist(data: {}, family: {}, flags: {flags}, expected: {})",lit(&data),lit(&opts.device_family),lit(rendered.as_bytes()));
    }
    for (i,value) in [json!({}),json!({"apple":{}}),json!({"apple":{"launchLink":true}}),json!({"apple":{"launchLink":false}}),json!({"apple":{"launchLink":null}}),json!({"apple":{"launchLink":"false"}}),json!({"apple":{"launchLink":0}}),json!({"apple":{"launchLink":[]}}),json!({"apple":{"launchLink":{}}}),json!({"apple":null}),json!({"apple":false}),json!({"apple":"off"}),json!({"apple":[]}),json!({"app":{"id":"org.exact.invalid","name":"Invalid"},"apple":{"launchLink":"false"}})].into_iter().enumerate(){
        let answer=launch_link(&value);
        let expected=match answer{Ok(true)=>1,Ok(false)=>0,Err(ref e) if e.to_string().contains("must be an object")=>2,Err(_)=>3};
        println!("pub fn test_launch_{i}() -> bool:\n\treturn at_ordering_launch({})=={expected}",lit(value.to_string().as_bytes()));
    }
    for (i,value) in [json!({}),json!({"worlds":{}}),json!({"worlds":{"world":"exact-game-plant-life"}}),json!({"worlds":[]}),json!({"worlds":{"world":""}}),json!({"worlds":{"world":42}}),json!({"worlds":{"":"exact-game-plant-life"}})].into_iter().enumerate(){
        let expected=worlds(&value).map(|map|map.len() as i32).unwrap_or(-1);
        println!("pub fn test_worlds_{i}() -> bool:\n\treturn at_ordering_worlds({})=={expected}",lit(value.to_string().as_bytes()));
    }
}
