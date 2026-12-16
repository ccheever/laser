use contract::{native, Manifest};
use serde_json::json;
use std::fs;
fn main() {
    let cwd=std::env::current_dir().unwrap();
    let app=cwd.join("native-source");
    if app.exists() {fs::remove_dir_all(&app).unwrap();}
    let dir=app.join("modules/linux");
    fs::create_dir_all(&dir).unwrap();
    let app=app.canonicalize().unwrap();
    let root=app.to_str().unwrap();
    let normalize=|s:&str|s.replace(root,"/fixture");
    let mut files=Vec::new();
    for name in ["", "z-quote\".rs", "a\\dash.rs"] {
        if !name.is_empty() {
            fs::write(dir.join(name),"").unwrap();
            files.push(format!("/fixture/modules/linux/{name}"));
            files.sort();
        }
        for table in [json!([]),json!(["self","detail-list","z9","aa-a0"]),
            json!({"linux":["linux"],"other":["ios"]})] {
            let manifest=Manifest{json:json!({"hatches":table}),..Default::default()};
            let mut words=native::hatches_on(&manifest,"linux").unwrap();
            let count=words.len();
            words.extend(files.clone());
            let output=native::rust_hatches(&app,&manifest,"linux").unwrap().unwrap_or_default();
            println!("{}",json!([true,count,words,normalize(&output)]));
        }
    }
    for name in ["","aA-é_09Z","z"] {
        if !name.is_empty() {
            let root=app.join("node_modules").join(name);
            let leaf=root.join("rust");
            fs::create_dir_all(&leaf).unwrap();
            fs::write(root.join("package.json"),r#"{"exports":{".":"./exact.json","./rust":"./rust/exact.json"}}"#).unwrap();
            fs::write(root.join("exact.json"),r#"{"kind":"interface"}"#).unwrap();
            let doc=json!({"kind":"implementation","implements":name,"targets":["linux"],"platform":"linux",
                "sources":{"rust":["a\"b.rs"]},"class":"api::Demo"});
            fs::write(leaf.join("exact.json"),doc.to_string()).unwrap();
            fs::write(leaf.join("a\"b.rs"),"").unwrap();
        }
        let extensions=["aA-é_09Z","z"];
        let rows=native::bound(&app,&extensions,"linux").unwrap();
        let mut fields:Vec<String>=vec![];
        for b in rows {
            fields.extend([b.extension,normalize(b.root.to_str().unwrap()),b.class]);
        }
        let output=native::rust_packages(&app,&extensions,"linux").unwrap();
        println!("{}",json!([false,0,fields,normalize(&output)]));
    }
    fs::remove_dir_all(&app).unwrap();
}
