// The server's transaction, undo and commit_reply call recorded provider
// boundaries. The script controls only their success or failure and
// the number of files returned by planning.
use std::collections::{BTreeMap,HashMap,VecDeque};
use std::path::{Path,PathBuf};
use std::cell::RefCell;
use serde_json::{json,Value};
type Snapshot=Vec<(String,String,String)>;
type Answer<T>=Result<T,Value>;
const ISSUED_LIMIT:usize=256;
#[derive(Default)]
struct Probe{trace:Vec<(u8,i32)>,fault:u8,files:u8,single:bool,unknown:bool}
thread_local!{static CALLS:RefCell<Probe>=RefCell::default();}
fn stage(op:u8,n:i32)->Answer<()>{
    CALLS.with(|x|{
        let mut p=x.borrow_mut();
        let value=if p.fault==op{-1}else{n};
        p.trace.push((op,value));
        if value<0{return Err(json!({"stage":op}));}
        Ok(())
    })
}
fn step(op:u8)->Answer<()>{stage(op,0)}
fn required(_: &Value,_:&str)->Answer<String>{step(6)?;Ok("old".into())}
fn seen_files(_: &Value,k:&str)->Answer<BTreeMap<String,String>>{
    step(if k=="files"{3}else{4})?;Ok(BTreeMap::new())
}
fn files_json(_: &Snapshot)->Value{Value::Null}
#[derive(Clone)]
enum Op{SetToken{name:String,value:String,when:Vec<()>,at:Option<u32>,comment:Option<String>},Other}
fn operations()->Vec<(String,Op)>{
    let op=if CALLS.with(|p|p.borrow().single){
        Op::SetToken{name:"brand".into(),value:"red".into(),when:vec![],at:None,comment:None}
    }else{Op::Other};
    vec![("app.forma".into(),op)]
}
mod forma_contract{
    use super::*;
    pub type ContractOp=();
    pub fn split(_: &Value)->Answer<(Value,())>{step(1)?;Ok((Value::Null,()))}
    pub fn files(_:(),_:&Snapshot)->Answer<Vec<(String,ContractOp)>>{step(13)?;Ok(vec![])}
}
mod forma_ops{
    use super::*;
    pub fn parse_ops(_:&Value,_:&str)->Answer<Vec<(String,Op)>>{step(2)?;Ok(operations())}
    pub fn param_names(_:&mut [(String,Op)],_:&Snapshot,_:&())->Answer<()>{step(15)}
}
mod contract{
    pub mod forma_params{
        use super::super::*;
        pub fn params_of(_:&Path){step(9).unwrap();}
    }
}
mod forma_packages{
    use super::*;
    pub fn ops(_:&mut [(String,Op)],_:&(),_:Option<&Path>,_:&str,_:&str,_:bool)->Answer<()>{step(11)}
    pub fn read_only<'a>(_:&(),_:&Path,_:impl Iterator<Item=&'a str>)->Answer<()>{step(12)}
}
#[derive(Clone)]
struct Issued{ops:Vec<(String,Op)>}
struct Server{dir:PathBuf,design:String,issued:HashMap<String,Issued>,order:VecDeque<String>}
struct Planned{files:Vec<(String,String,Vec<Op>)>}
impl Server {
    fn writer(&self,_:&Value)->Answer<String>{step(5)?;Ok("writer".into())}
    fn snapshot(&self)->Answer<Snapshot>{step(8)?;Ok(vec![])}
    fn read_files(&self,absent:bool)->Answer<Snapshot>{assert!(absent);self.snapshot()}
    fn app_params(&self)->std::rc::Rc<()>{std::rc::Rc::new(())}
}
include!("transaction_body.rs");
fn main(){
    for line in std::fs::read_to_string("transaction.ndjson").unwrap().lines(){
        let (kind,files,single,fault,unknown,texts,restore):(u8,u8,bool,u8,bool,bool,bool)=serde_json::from_str(line).unwrap();
        CALLS.with(|x|*x.borrow_mut()=Probe{trace:vec![],fault,files,single,unknown});
        let mut server=Server{dir:"app".into(),design:"app.forma".into(),
            issued:HashMap::from([("old".to_string(),Issued{ops:operations()})]),order:VecDeque::from(["old".to_string()])};
        let req=json!({"texts":texts,"restore":restore,"ops":[]});
        let reply=|result:Answer<Value>|{
            step(26).unwrap();
            match result{Ok(ok)=>json!({"ok":ok}),Err(e)=>json!({"error":e})}
        };
        let out=if kind==0{vec![reply(server.transaction(&req,false))]}else{server.commit_reply(&req,reply,kind==2)};
        if out.len()==2{assert_eq!(out[1]["event"],"changed");step(27).unwrap();}
        CALLS.with(|x|println!("{}",json!([x.borrow().trace,out[0]["error"]["stage"].as_u64().unwrap_or_default()])));
    }
}
