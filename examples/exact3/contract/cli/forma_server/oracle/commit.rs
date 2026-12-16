// In scratch, replace only the file host, provider boundaries and
// process termination. The commit and complete_or_exit bodies decide
// whether to clean, publish, withdraw, recover, or stop.
use serde_json::{json,Value};
use std::cell::RefCell;
use std::path::{Path,PathBuf};
type Op=();
type Errno=String;
#[derive(Default)]
struct Host {
    faults:Vec<(u8,usize,i32)>,
    trace:Vec<(u8,usize,i32)>,
    crash:bool,
    next:u64,
    files:usize,
}
thread_local!{static IO:RefCell<Host>=RefCell::default();}
fn step(op:u8,idx:usize,ok:i32)->Result<i32,Errno>{
    IO.with(|x|{
        let mut h=x.borrow_mut();
        let result=h.faults.iter().find(|f| f.0==op && f.1==idx).map(|f|f.2).unwrap_or(ok);
        h.trace.push((op,idx,result));
        if result<0{Err(format!("failed {op}"))}else{Ok(result)}
    })
}
fn action(op:u8,idx:usize)->Result<(),Errno>{step(op,idx,0).map(|_|())}
fn last()->u8{IO.with(|x|x.borrow().trace.last().unwrap().0)}
fn had(op:u8)->bool{IO.with(|x|x.borrow().trace.iter().any(|e|e.0==op))}
fn tmp_index(p:&Path)->usize{
    let name=p.file_name().unwrap().to_str().unwrap();
    let number:usize=name.strip_prefix("forma-Q-").unwrap().strip_suffix(".tmp").unwrap().parse().unwrap();
    number-1-IO.with(|x|x.borrow().next) as usize
}
fn destination(p:&Path)->usize{p.file_name().unwrap().to_str().unwrap()[1..].parse().unwrap()}
fn read_plain(path:&Path)->Result<Option<Vec<u8>>,Errno>{
    if path.ends_with("forma.journal"){
        return Ok((step(if last()==23{24}else{2},0,0)?>0).then(Vec::new));
    }
    let landed=had(18);
    let status=step(if landed{19}else{12},destination(path),1)?;
    let value=if status==2{"other"}else if landed{"new"}else{"old"};
    Ok((status>0).then(||value.as_bytes().to_vec()))
}
fn sync_dir(_: &Path)->Result<(),Errno>{
    action(match last(){2|5=>6,10=>11,15=>16,16=>17,20=>21,x=>panic!("{x}")},0)
}
fn digest(data:&[u8])->String{String::from_utf8(data.to_vec()).unwrap()}
fn files_json(_: &())->Value{Value::Null}
fn no_follow(f:&mut OpenOptions)->&mut OpenOptions{f}
struct OpenOptions;
impl OpenOptions{
    fn new()->Self{Self}
    fn write(&mut self,ok:bool)->&mut Self{assert!(ok);self}
    fn create_new(&mut self,ok:bool)->&mut Self{assert!(ok);self}
    fn open(&self,p:impl AsRef<Path>)->Result<Handle,Errno>{
        let p=p.as_ref();
        let (op,idx)=if p.ends_with("forma.journal.tmp"){(7,0)}else{(3,tmp_index(p))};
        action(op,idx)?;
        Ok(Handle{op,idx})
    }
}
struct Handle{op:u8,idx:usize}
impl Handle {
    fn write_all(&mut self,data:&[u8])->Result<(),Errno>{
        if self.op==3{assert_eq!(data,b"new");}
        else {
            let v:Value=serde_json::from_slice(data).unwrap();
            assert_eq!(v["renames"].as_array().unwrap().len(),IO.with(|x|x.borrow().files));
        }
        action(self.op+1,self.idx)
    }
    fn sync_all(&self)->Result<(),Errno>{ action(self.op+2,self.idx) }
}
mod host{
    use super::*;
    pub fn rename(a:impl AsRef<Path>,b:impl AsRef<Path>)->Result<(),Errno>{
        if a.as_ref().ends_with("forma.journal.tmp"){return action(10,0);}
        let n=tmp_index(a.as_ref());
        assert_eq!(n,destination(b.as_ref()));
        action(13,n)
    }
    pub fn remove_file(p:impl AsRef<Path>)->Result<(),Errno>{
        let p=p.as_ref();
        if p.ends_with("forma.journal.tmp"){return action(23,0);}
        if p.ends_with("forma.journal"){return action(if last()==12{20}else{15},0);}
        action(if matches!(last(),3..=5){22}else{25},tmp_index(p))
    }
}
struct Rename{tmp:String,file:String,digest:String,before:String}
struct Server{dir:PathBuf,session:String,next:u64}
impl Server{
    fn same_state(&self)->Result<(),Errno>{action(1,0)}
    fn state(&self)->PathBuf{self.dir.join(".exact")}
    fn sync_files<'a>(&self,_:impl Iterator<Item=&'a str>)->Result<(),Errno>{action(14,0)}
    fn recheck(&mut self){let _=action(26,0);}
    fn snapshot(&self)->Result<(),Errno>{action(27,0)}
    fn recover(&self)->Result<(),Errno>{action(18,0)}
}
macro_rules! eprintln {($($arg:tt)*)=>{{}}}
macro_rules! stop {($($arg:tt)*)=>{{return Err(json!({"stop":true}));}}}
include!("commit_body.rs");
fn main(){
    for line in std::fs::read_to_string("commit.ndjson").unwrap().lines(){
        let (n,m,start,crash,faults):(usize,usize,u64,bool,Vec<(u8,usize,i32)>)=serde_json::from_str(line).unwrap();
        IO.with(|x|*x.borrow_mut()=Host{faults,next:start,files:n,crash,..Host::default()});
        let mut s=Server{dir:"app".into(),session:"Q".to_string(),next:start};
        let files=(0..n).map(|i|(format!("f{i}"),"new".to_string(),vec![])).collect::<Vec<_>>();
        let expected=(0..m).map(|i|(format!("f{i}"),"old".to_string())).collect::<Vec<_>>();
        let code=match s.commit(&files,&expected) {
            Ok(())=>1,
            Err(e) if e["conflict"]==true=>3,
            Err(e) if e["stop"]==true=>4,
            Err(e) if e["crash"]==true=>5,
            Err(_)=>2,
        };
        IO.with(|x|println!("{}",json!([x.borrow().trace,s.next,code])));
    }
}
