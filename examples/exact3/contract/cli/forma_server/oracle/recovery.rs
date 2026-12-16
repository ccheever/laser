// Exercise the private recovery algorithm on a script of paths, reads
// and host outcomes. A reported failure must leave the same trace.
use std::cell::RefCell;
use std::path::{Path,PathBuf};
use serde_json::json;
#[derive(Default)]
struct Host {
    states:Vec<u8>, trace:Vec<[i32;4]>, fault:i32, removed:bool
}
thread_local!{ static IO:RefCell<Host>=RefCell::default(); }
fn step(op:i32,i:usize,result:i32,digest:u8)->Result<(),String>{
    IO.with(|x|{
        let mut h=x.borrow_mut();
        let failed=h.fault==op;
        h.trace.push([op,i as i32,if failed{-1}else{result},digest as i32]);
        if failed{Err(format!("fault {op}"))}else{Ok(())}
    })
}
fn index(path:&Path)->usize {
    path.file_name().unwrap().to_str().unwrap()[1..].parse().unwrap()
}
fn read_plain(path:&Path)->Result<Option<Vec<u8>>,String>{
    if path.ends_with("forma.journal"){
        let ok=IO.with(|x|x.borrow().fault!=99);
        step(1,0,ok as i32,0)?;
        return Ok(ok.then(Vec::new));
    }
    let tmp=path.starts_with("app/.exact");
    let i=index(path);
    let code=IO.with(|x|x.borrow().states[2*i+usize::from(!tmp)]);
    step(if tmp{4}else{5},i,i32::from(code!=0),code)?;
    Ok((code!=0).then(||vec![96+code]))
}
fn digest(data:&[u8])->String{String::from_utf8(data.to_vec()).unwrap()}
fn sync_dir(_: &Path)->Result<(),String>{
    step(if IO.with(|x|x.borrow().removed){9}else{3},0,0,0)
}
fn withdraw(){step(10,0,0,0).unwrap();}
mod host {
    use super::*;
    pub fn rename(tmp:&Path,dest:PathBuf)->Result<(),String>{
        assert_eq!(index(tmp),index(&dest));step(6,index(tmp),0,0)
    }
    pub fn remove_file(_: &Path)->Result<(),String>{
        step(8,0,0,0)?;
        IO.with(|x|x.borrow_mut().removed=true);
        Ok(())
    }
}
struct Rename{ tmp:String,file:String,before:String,digest:String }
struct Server {dir:PathBuf}
impl Server {
    fn state(&self)->PathBuf{self.dir.join(".exact")}
    fn journal(&self,_:&[u8])->Result<Vec<Rename>,String>{
        let n=IO.with(|x|x.borrow().states.len()/2);
        step(2,0,n as i32,0)?;
        Ok((0..n).map(|i|Rename{tmp:format!("t{i}"),file:format!("f{i}"),before:"a".into(),digest:"b".into()}).collect())
    }
    fn sync_files<'a>(&self,files:impl Iterator<Item=&'a str>)->Result<(),String>{
        assert_eq!(files.count()*2,IO.with(|x|x.borrow().states.len()));step(7,0,0,0)
    }
}
macro_rules! eprintln { ($($arg:tt)*)=>{{let _=format_args!($($arg)*);withdraw();}} }
include!("recover.rs");
fn main(){
    let server=Server{dir:PathBuf::from("app")};
    for line in std::fs::read_to_string("recover.ndjson").unwrap().lines(){
        let (states,fault):(Vec<u8>,i32)=serde_json::from_str(line).unwrap();
        IO.with(|x|*x.borrow_mut()=Host{states,fault,..Host::default()});
        let err=server.recover().err().unwrap_or_default();
        let code=if err.is_empty(){0}else if err.contains("fault"){fault}
            else if err.contains("is not the text"){11}
            else if err.contains("neither its new text"){12}
            else if err.contains("part of it landed"){13}
            else{panic!("{err}")};
        IO.with(|x|println!("{}",json!([x.borrow().trace,code])));
    }
}
