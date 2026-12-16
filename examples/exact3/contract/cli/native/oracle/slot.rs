use contract::native::native_slot;
use serde_json::json;
use std::{fs, path::Path};

fn main() {
    let root=std::env::current_dir().unwrap().join("slot-app");
    let dependency=root.join("node_modules/test");
    fs::create_dir_all(&dependency).unwrap();
    let root=root.canonicalize().unwrap();
    let write=|path:&Path,s:&str| fs::write(path,s).unwrap();
    let app=root.join("package.json");
    write(&app,r#"{"dependencies":{"test":"*"}}"#);
    write(&dependency.join("package.json"),"{}");
    write(&dependency.join("entry.rs"),"");
    let decl=dependency.join("exact.json");
    let mut cases:Vec<String>=["null","{}","{\"native\":null}","{\"native\":1}",
        "{\"native\":{\"rust\":0}}","{\"native\":{\"rust\":\"entry.rs\"}}",
        "{\"native\":{\"rust\":\"entry.rs\",\"class\":true}}","[","{","!","{\"native\":"]
        .into_iter().map(String::from).collect();
    let mut names=["_", "a", "A", "Z", "z","a0","_9","A::b","::","::Foo","a:","a::","a:::b",
        "a::::b","a:b","_::0","a::b1::C","é","a-","0a","x/","", "x;","@","[","{","`","type"]
        .into_iter().map(String::from).collect::<Vec<_>>();
    let mut seed=37u32;
    for _ in 0..32 {
        seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
        names.push(format!("A::{}{}",(seed%128) as u8 as char,seed>>8));
    }
    for name in names {
        cases.push(json!({"native":{"class":name,"rust":"entry.rs","extra":1}}).to_string());
    }
    for s in cases {
        write(&decl,&s);
        let (code,file,class,detail)=match native_slot(&root) {
            Ok(v)=>{
                let mut expected=vec![app.clone(),dependency.join("package.json"),decl.clone()];
                if let Some(slot)=v.slot {
                    expected.push(dependency.join("entry.rs").canonicalize().unwrap());
                    assert_eq!(v.watched,expected);
                    (1,slot.native["rust"].as_str().unwrap().to_owned(),slot.class,String::new())
                } else {
                    assert_eq!(v.watched,expected);
                    (0,String::new(),String::new(),String::new())
                }
            },
            Err(msg)=>{
                let mut detail=String::new();
                let code=if msg.starts_with("bake-native-class:") {-5}
                else if msg.starts_with("bake-native-source:") {-4}
                else {
                    detail=msg.split_once("is not JSON: ").unwrap().1.to_owned();
                    -10-detail.len() as i32
                };
                (code,String::new(),String::new(),detail)
            }
        };
        println!("{}",json!([s,code,file,class,detail]));
    }
    fs::remove_file(&decl).unwrap();
    let empty=native_slot(&root).unwrap();
    assert_eq!(empty.watched,[app,dependency.join("package.json"),dependency.clone()]);
    fs::remove_dir_all(root).unwrap();
}
