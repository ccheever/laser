//! Capture load order and versioned key bytes with an opaque Inputs provider.
use std::{collections::BTreeSet,path::{Path,PathBuf}};
use sha2::{Sha256,Digest};
type Result<T>=std::result::Result<T,String>;
fn root()->PathBuf {std::env::args_os().nth(2).unwrap().into()}
fn hex(s:&str)->String {s.as_bytes().iter().map(|x|format!("{x:02x}")).collect()}
mod inputs {
    use super::*;
    pub struct Inputs;
    impl Inputs {
        pub fn load(sdk:&str,p:&BTreeSet<&str>,t:&BTreeSet<&str>,_:&[Vec<String>],_:impl Fn(&Path)->std::io::Result<Vec<u8>>)->Result<Self>{
            println!("inputs {sdk}");
            for name in p {println!("package {}",hex(name))}
            for name in t {println!("target {}",hex(name))}
            Ok(Self)
        }
        pub fn key(&self,p:&str,t:&str,args:&[String])->String {
            let mut h=Sha256::new();
            frame(&mut h,p.as_bytes());
            frame(&mut h,t.as_bytes());
            for a in args {frame(&mut h,a.as_bytes())}
            let key=format!("{:x}",h.finalize());
            println!("key {key}");
            key
        }
    }
    include!("frame_original.rs");
}
include!("select_original.rs");
fn main(){
    let mut argv=std::env::args().skip(1);
    let sim=argv.next().unwrap()=="1";
    let _=argv.next();
    let (platform,sdk,resource)=names(sim);
    println!("names {platform} {sdk} {resource}");
    let mut recipes=Vec::new();
    while let Some(count)=argv.next() {
        let n=count.parse::<usize>().unwrap();
        recipes.push(argv.by_ref().take(n).collect());
    }
    match Catalogue::load_recipes(sim,recipes,|p|std::fs::read(p)) {
        Err(e)=>println!("error {e}"),
        Ok(c)=>{
            println!("result {}",c.key);
            println!("directory {}",hex(c.directory.to_str().unwrap()));
            println!("scratch {}",hex(c.scratch.to_str().unwrap()));
        }
    }
    for key in ["","/replace","name/x"] {println!("path {}",hex(directory(sim,key).to_str().unwrap()))}
}
