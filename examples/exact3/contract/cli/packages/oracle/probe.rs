#![allow(dead_code)]
extern crate self as cli_k;
include!("probe_modules.rs");
#[path="probe_json.rs"] mod predicates;
#[path="probe_files.rs"] mod captures;
#[path="probe_permissions.rs"] mod cycles;
#[path="probe_reader.rs"] mod queries;
use serde_json::json;
use std::collections::BTreeSet;
use std::fs;
include!("probe_placed.rs");

mod resolve {
    use std::{fs,io,path::{Path,PathBuf}};
    pub struct Resolved { pub key:PathBuf }
    impl Resolved {
        pub fn read(&self,_:&Path)->io::Result<String>{fs::read_to_string(&self.key)}
    }
    pub fn read_under(_:&Path,p:&Path)->io::Result<String>{fs::read_to_string(p)}
}
fn skip(name:&str)->bool {
    std::env::var("SKIP_ENTRY").as_deref()==Ok(name)
}
fn main(){
    assert!(predicates::is_json(&json!("json<string>")));
    assert!(predicates::json_holds("string"));
    let p=json!([{"name":"a","grantedBy":"b"},{"name":"b","grantedBy":"a"}]);
    assert!(cycles::acyclic(p.as_array().unwrap()).unwrap_err().contains("granted by"));
    let dir=std::env::current_dir().unwrap().join("probe-input");
    fs::create_dir_all(&dir).unwrap();
    let r=resolve::Resolved{key:dir.join("exact.json")};
    let mut store=captures::DeclarationFiles::default();
    let value="loan".repeat(90);
    fs::write(&r.key,&value).unwrap();
    let a=store.read(&r,&dir).unwrap();
    assert_eq!(a.as_ref(),value);
    fs::write(&r.key,"new").unwrap();
    let b=store.read_at(&dir,&r.key).unwrap();
    assert!(std::sync::Arc::ptr_eq(&a,&b));
    assert_eq!(store.read_at(&dir.join("absent"),&r.key).unwrap_err().to_string(),
               "keep the declaration inside its authorized root");
    assert_eq!(queries::query(0,b"null","").unwrap(),b"{}");
    queries::query(1,br#"{"grants":["one"],"scheme":"a"}"#,"").unwrap();
    assert_eq!(queries::names(2,br#"{"dependencies":{"a":1}}"#,""),["a"]);
    assert_eq!(queries::query(3,b"{}","a").unwrap(),b"false");
    assert_eq!(queries::names(4,br#"{"groups":{"a":["v"]}}"#,"a"),["v"]);
    queries::query(5,b"{}","[]").unwrap();
    assert_eq!(queries::query(7,br#""@x/name""#,"").unwrap(),b"name");
    queries::query(8,br#"[{"name":"pkg","kind":"interface"},null,false]"#,"").unwrap();
    assert_eq!(queries::query(9,br#"["tag",null,"p"]"#,"").unwrap(),b"insert");
    include!("probe_plan.rs");
}
