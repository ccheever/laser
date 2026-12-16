use super::{json, Value, fs};
use std::path::{Path, PathBuf};
use super::object;

fn read_under(_root:&Path,path:&Path)->std::io::Result<String> { fs::read_to_string(path) }

#[derive(Default)]
struct DeclarationFiles { reads:Vec<PathBuf> }
impl DeclarationFiles {
    fn read_at(&mut self,root:&Path,path:&Path)->std::io::Result<String> {
        self.reads.push(path.strip_prefix(root).unwrap().to_owned());
        read_under(root,path)
    }
}
include!("providers_ref.rs");

pub fn cases() {
    let dir = super::root::sdk_root().join("providers");
    fs::create_dir_all(dir.join("host")).unwrap();
    let root = dir.canonicalize().unwrap();
    let path = root.join("host/exact.json");
    fs::write(&path,"{}").unwrap();
    for key in ["",".","./","./é","./ß/sub","./x\0y"] {
        let v = json!({"exports":{(key):"./host/exact.json"}});
        let (status,value)=match exported_owner("@scope/pkg",&root,&path,&v) {
            Ok(name)=>(1,name), Err(error)=>(2,error)
        };
        println!("{}",json!([0,"@scope/pkg",key,status,value]));
    }
    let body = "{ \"kind\": \"implementation\" }\n";
    for key in [".","./host","./","other","./foo/🚀"] {
        for target in ["","./x","./exact.json","./host/exact.json","/exact.json","odd/exact.json",
                       "./host/../exact.json","././exact.json",".//exact.json","./host//exact.json",
                       "./host/exact.jsonx","./host/xexact.json","./.x/exact.json","./.../exact.json"] {
            for sub in ["",".x","...","host"] {
                fs::create_dir_all(root.join(sub)).unwrap();
                fs::write(root.join(sub).join("exact.json"),body).unwrap();
            }
            fs::write(root.join("package.json"),json!({"exports":{(key):target}}).to_string()).unwrap();
            let mut captures=DeclarationFiles::default();
            let (status,value)=match endorsed(&root,&mut captures) {
                Err(err)=>(2,err),
                Ok(rows) if rows.is_empty()=>{ assert!(captures.reads.is_empty()); (0,String::new()) },
                Ok(rows)=>{
                    assert_eq!(rows.len(),1);
                    assert_eq!(rows[0].subpath,&key[2..]);
                    assert_eq!(captures.reads.len(),1);
                    (1,captures.reads[0].to_str().unwrap().to_owned())
                }
            };
            println!("{}",json!([1,key,target,status,value]));
        }
    }
    fs::write(root.join("package.json"),r#"{"exports":{"./host":"./host/exact.json"}}"#).unwrap();
    for s in ["{}","{\"kind\":\"interface\"}","{\"kind\":\"implementatioN\"}",body,
              "{\"kind\":\"implementation\"}", "{\"kind\":\"implementation\",\"name\":\"🎨 💬 abcdefghijklmnopqrstuvwxyz\"}"] {
        fs::write(&path,s).unwrap();
        let kind=serde_json::from_str::<Value>(s).unwrap()["kind"].as_str().unwrap_or("").to_owned();
        let digest=endorsed(&root,&mut Default::default()).unwrap().pop().map(|x|x.digest).unwrap_or_default();
        println!("{}",json!([2,kind,s,0,digest]));
    }
}
