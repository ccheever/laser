// Keep start and same_state, replacing filesystem completions with a
// script. The recorder keeps the lifetime of the held lock visible.
use std::cell::RefCell;
use std::io::{Error,ErrorKind,Result as IoResult};
use std::path::{Component,Path,PathBuf};
use serde_json::json;
#[derive(Default)]
struct Host {
    fault:u8, value:i32, trace:Vec<(u8,i32)>, real:PathBuf
}
thread_local!{static IO:RefCell<Host>=RefCell::default();}
fn step(op:u8,ok:i32)->IoResult<i32>{
    IO.with(|x|{
        let mut h=x.borrow_mut();
        let value=if h.fault==op{h.value}else{ok};
        h.trace.push((op,value));
        if value<0{Err(Error::other("failure"))}else{Ok(value)}
    })
}
fn last()->u8{IO.with(|x|x.borrow().trace.last().unwrap().0)}
struct Meta(i32);
impl Meta{
    fn is_dir(&self)->bool{self.0==1}
    fn is_file(&self)->bool{self.0==2}
}
fn identity(m:&Meta)->(u64,u64){(11,m.0 as u64)}
fn canonicalise(dir:&Path)->IoResult<PathBuf>{
    if last_or_zero()==0{step(1,0)?;return Ok(dir.to_owned());}
    step(4,0)?;
    Ok(IO.with(|x|x.borrow().real.clone()))
}
fn last_or_zero()->u8{IO.with(|x|x.borrow().trace.last().map(|t|t.0).unwrap_or_default())}
fn symlink_metadata(_:impl AsRef<Path>)->IoResult<Meta>{
    let value=match last(){4=>step(5,0)?,12=>step(13,1)?,13=>step(14,2)?,x=>panic!("{x}")};
    if value==0{return Err(ErrorKind::NotFound.into());}
    Ok(Meta(value))
}
fn create_dir(_:&Path)->IoResult<()>{step(6,0).map(|_|())}
fn sync_dir(_:&Path)->IoResult<()>{
    step(match last(){6=>7,5|7=>8,15=>16,x=>panic!("{x}")},0).map(|_|())
}
struct OpenOptions;
impl OpenOptions{
    fn new()->Self{Self}
    fn create(&mut self,v:bool)->&mut Self{assert!(v);self}
    fn truncate(&mut self,v:bool)->&mut Self{assert!(!v);self}
    fn write(&mut self,v:bool)->&mut Self{assert!(v);self}
    fn open(&self,_:PathBuf)->IoResult<Lock>{step(9,43)?;Ok(Lock)}
}
fn no_follow(f:&mut OpenOptions)->&mut OpenOptions{f}
struct Lock;
impl Drop for Lock{fn drop(&mut self){let _=step(18,0);}}
impl Lock{
    fn try_lock(&self)->IoResult<()>{step(10,0).map(|_|())}
    fn metadata(&self)->IoResult<Meta>{step(12,0)?;Ok(Meta(2))}
}
struct Server{dir:PathBuf,_lock:Lock,lock_id:(u64,u64),design:String}
impl Server{
    fn recover(&self)->Result<(),String>{step(15,0).map(|_|()).map_err(|e|e.to_string())}
    fn sweep(&self){let _=step(17,0);}
}
include!("start.rs");
fn main(){
    for line in std::fs::read_to_string("start.ndjson").unwrap().lines(){
        let (root,real,fault,value):(String,String,u8,i32)=serde_json::from_str(line).unwrap();
        IO.with(|x|*x.borrow_mut()=Host{fault,value,real:PathBuf::from(&real),..Host::default()});
        let got=Server::start(Path::new(&root));
        let offset=got.as_ref().map(|s|real.len()-s.design.len()).ok();
        IO.with(|x|println!("{}",json!([x.borrow().trace,offset])));
        drop(got);
    }
}
