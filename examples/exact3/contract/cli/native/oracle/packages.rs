use contract::native::{bound,rust_packages};
use serde_json::{json,Value};
use std::{fs,path::Path};
fn write(path:&Path,v:Value) {fs::write(path,v.to_string()).unwrap();}
fn case(name:&str,target:&str,named:bool,direct:usize,docs:&[Value]){
    let root=std::env::current_dir().unwrap().join("binding-app");
    let modules=root.join("node_modules");
    let iface=modules.join(name);
    fs::create_dir_all(&iface).unwrap();
    let ext=name.rsplit('/').next().unwrap();
    write(&iface.join("exact.json"),json!({"kind":"interface"}));
    let mut exports=json!({".":"./exact.json"});
    let mut deps=json!({});
    let mut dirs=Vec::new();
    for (i,doc) in docs.iter().enumerate(){
        let key=format!("pkg{i}");
        let dir=if i<direct {
            deps[&key]=json!("*");
            let dir=modules.join(&key);
            fs::create_dir_all(&dir).unwrap();
            write(&dir.join("package.json"),json!({"exports":{".":"./exact.json"}}));
            dir
        }else{
            exports[format!("./{key}")]=json!(format!("./{key}/exact.json"));
            let dir=iface.join(&key);
            fs::create_dir_all(&dir).unwrap();
            dir
        };
        write(&dir.join("exact.json"),doc.clone());
        fs::write(dir.join("lib.rs"),"").unwrap();
        dirs.push(dir.canonicalize().unwrap());
    }
    write(&iface.join("package.json"),json!({"exports":exports}));
    write(&root.join("package.json"),json!({"dependencies":deps}));
    if named {write(&root.join("app.json"),json!({"implementations":{(name):{(target):"pkg0"}}}));}
    let (code,index,class)=match bound(&root,&[ext,ext],target) {
        Ok(v) if v.is_empty()=>(0,0,String::new()),
        Ok(v)=>{
            assert_eq!(v.len(),1);
            assert_eq!(v[0].extension,ext);
            let i=dirs.iter().position(|d|d.join("lib.rs")==v[0].root).unwrap();
            (1,i,v[0].class.clone())
        }
        Err(e) if e.contains("not installed")=>(-3,0,String::new()),
        Err(e) if e.contains("does not implement")=>(-4,0,String::new()),
        Err(e) if e.starts_with("bake-implementation-ambiguous: pkg0 and pkg1")=>(-5,0,String::new()),
        Err(e) if e.starts_with("bake-implementation-class:")=>(-6,0,String::new()),
        Err(e)=>panic!("{e}")
    };
    let mut module=String::new();
    if code==1 {
        let text=rust_packages(&root,&[ext],target).unwrap();
        module=text.lines().find_map(|s|s.strip_prefix("mod ")).unwrap().trim_end_matches(';').to_owned();
    }
    println!("{}",json!([name,target,named,direct,docs,code,index,class,ext,module]));
    fs::remove_dir_all(root).unwrap();
}

fn main(){
    let name="@scope/a-é_09Z";
    let doc=json!({"kind":"implementation","implements":format!("{name}@1"),"targets":["web","linux"],
        "platform":"linux","class":"A::B","sources":{"rust":["lib.rs","other.rs"]}});
    let other=json!({"class":"Two","kind":"implementation","implements":format!("{name}@"),"targets":["linux"],
        "platform":"windows","sources":{"rust":["lib.rs"]}});
    let linux=|named,d,docs:&[Value]|case(name,"linux",named,d,docs);
    linux(true,0,&[]);
    linux(false,0,&[]);
    linux(true,1,&[doc.clone()]);
    linux(true,2,&[doc.clone(),other.clone()]);
    linux(true,1,&[json!({"kind":"implementation","targets":["linux"]})]);
    linux(false,2,&[doc.clone(),other.clone()]);
    linux(false,1,&[doc.clone(),other.clone()]);
    linux(false,0,&[other.clone(),doc.clone()]);
    linux(false,1,&[json!({}),other.clone()]);
    linux(false,2,&[json!({}),other.clone()]);
    for (key,v) in [
        ("kind",json!("interface")),("implements",json!(name)),("implements",json!("no@1")),
        ("implements",json!(1)),("targets",json!(["android"])),("targets",json!([])),
        ("targets",json!("linux")),("platform",json!("ios")),("class",json!(null)),
        ("sources",json!({})),("sources",json!({"rust":[]})),("sources",json!({"rust":[false]}))
    ] {
        let mut m=doc.clone();
        m[key]=v;
        linux(true,1,&[m.clone()]);
        linux(false,1,&[m,other.clone()]);
    }
    let mut plain=doc;
    plain["implements"]=json!("gamepad");
    plain["targets"]=json!(["windows"]);
    case("gamepad","windows",false,1,&[plain]);
}
