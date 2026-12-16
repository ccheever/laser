// Replace only the host boundaries in the probe harvest. The messages
// here are scripted completions. No process has reported these results.
use std::path::{Path,PathBuf};
use std::fs;
use serde_json::json;
use std::cell::Cell;
thread_local! {
    static BUILDS:Cell<usize> = const { Cell::new(0) };
    static RUNS:Cell<usize> = const { Cell::new(0) };
}
fn repo_root() -> PathBuf { PathBuf::from(std::env::var_os("RUST_TREE").unwrap()) }

fn stage(files:&[&Path], defines:&[&str], out:&Path) {
    let i=BUILDS.get();
    BUILDS.set(i+1);
    let dir=PathBuf::from(format!("swift/{i}"));
    fs::create_dir_all(&dir).unwrap();
    let mut names=vec![];
    for file in files {
        let name=file.file_name().unwrap().to_str().unwrap();
        fs::copy(file,dir.join(name)).unwrap();
        names.push(name);
    }
    println!("{}",json!(["build",i,names,defines,out.file_name().unwrap().to_str()]));
}

struct Simulator { id:String }
impl Simulator {
    fn fresh_named(name:&str)->Result<Self,String> { Ok(Self{id:name.to_string()}) }
}
fn simctl(args:&[&str])->exact_apple_tool::Result<String> {
    let i=RUNS.get();
    RUNS.set(i+1);
    let (ok,message)=SCRIPT[i];
    let name=Path::new(args[2]).file_name().unwrap().to_str().unwrap();
    println!("{}",json!(["marker",i,args[1],name,&args[3..],ok,message]));
    if ok { Ok(message.into()) } else { Err(exact_apple_tool::Failure::Internal(message.into())) }
}

trait TraceReplace {
    fn seeded(&self, from:&str, to:&str)->String;
    fn first(&self, from:&str, to:&str, n:usize)->String;
}
impl TraceReplace for str {
    fn seeded(&self, from:&str, to:&str)->String { self.first(from,to,usize::MAX) }
    fn first(&self, from:&str, to:&str, n:usize)->String {
        let result=self.replacen(from,to,n);
        println!("{}",json!(["change",BUILDS.get(),self,from,to,n==1,result]));
        result
    }
}
include!("probes.inc");
fn main(){
    multiline::collect();
    recycled_label::collect();
    assert_eq!(RUNS.get(),SCRIPT.len());
    assert_eq!(BUILDS.get(),SCRIPT.len());
}
