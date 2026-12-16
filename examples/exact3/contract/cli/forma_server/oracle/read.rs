// Keep method selection, hello, lookup, use-site classification and
// exporter choices. Each provider records its call and supplies the
// requested successful value or a scripted error.
use std::cell::{Cell,RefCell};
use std::path::{Path,PathBuf};
use serde_json::{json,Value};
type Answer=Result<Value,Value>;
type Snapshot=Vec<String>;
struct Server {asked:Cell<u64>,design:String,dir:PathBuf,client:Option<String>,vocab:()}
struct Walk{graph:()}
#[derive(Default)]
struct Probe {kind:u8,fault:u8,trace:Vec<(u8,i32)>}
thread_local!{static IO:RefCell<Probe>=RefCell::default();}
fn stage(op:u8,ok:i32)->Answer{
    IO.with(|x|{
        let mut p=x.borrow_mut();
        let status=if p.fault==op{-1}else{ok};
        p.trace.push((op,status));
        if status<0{Err(json!({"stage":op}))}else{Ok(json!(op))}
    })
}
fn mark(op:u8)->Answer{stage(op,0)}
fn optional(v:&Value,key:&str)->Result<Option<String>,Value>{
    match key{
        "file"=>{stage(12,i32::from(v["file"]=="other"))?;}
        "client"=>{mark(1)?;}
        "kind"=>{mark(22)?;}
        _=>unreachable!()
    }
    Ok(v[key].as_str().map(str::to_string))
}
fn required(_:&Value,_:&str)->Result<String,Value>{mark(6)?;Ok("token".into())}
fn files_json(_:&Snapshot)->Value{Value::Null}
fn no_token(_:&exact_forma::Folding,_:&str)->Value{json!({"stage":11})}
fn refused(_:&str,e:Value)->Value{e}
mod exact_forma{
    use super::*;
    pub const FORMAT:u32=1;
    pub enum Kind{Duration,Easing,Other}
    pub struct Token{pub name:String,pub kind:Kind}
    pub struct Folding{pub icons:Vec<Token>,pub tokens:Vec<Token>}
    pub mod export{
        use super::*;
        pub fn dtcg(_:&Folding,_:&())->Answer{mark(25)}
        pub fn digest(_:&Value)->Value{mark(26).unwrap()}
    }
}
mod forma_export{
    use super::*;
    pub fn keep(_:&Path,_:&Value)->Result<PathBuf,String>{mark(27).map_err(|_|"keep".to_string())?; Ok("file".into())}
}
mod contract{
    pub mod forma_uses{
        use super::super::*;
        pub fn shown(_:&Path,_:&Path)->Value{mark(28).unwrap()}
    }
}
mod forma_packages{
    use super::*;
    pub fn packaged(_:&(),_:&mut Value,_:bool){mark(3).unwrap();}
    pub fn watched(_:&Path,_:&())->Value{mark(4).unwrap()}
    pub fn assets(_:&(),_:&mut Value,_:&()){mark(5).unwrap();}
}
mod forma_import{
    use super::*;
    include!("marks.rs");
    pub fn plan(_: &Value,_:Option<&str>,_:&[String])->Answer{mark(35)}
}
mod forma_history{
    use super::*;
    pub fn compare(_: &Value)->Answer{mark(33)}
    pub fn revert_plan(_: &Value,_:&[String])->Answer{mark(34)}
}
impl Server{
    fn describe(&self,_:&Value)->Answer{mark(29)}
    fn resolve(&self,_:&Value)->Answer{mark(30)}
    fn explain(&self,_:&Value)->Answer{mark(31)}
    fn present(&self,v:Value)->Value{mark(32).unwrap();v}
    fn transaction(&self,_:&Value,_:bool)->Answer{unreachable!()}
    fn scrub_fold(&self,_:&Value)->Answer{mark(36)}
    fn commit_reply(&self,_:&Value,_:impl Fn(Answer)->Value,_:bool)->Vec<Value>{unreachable!()}
    fn read_files(&self,absent:bool)->Result<Snapshot,Value>{assert!(absent);mark(2)?; Ok(vec![])}
    fn texts(&self)->Result<Vec<(String,String)>,Value>{self.read_files(true)?;Ok(vec![])}
    fn app_params(&self){}
    fn walk(&self)->Walk{Walk{graph:()}}
    fn token_of(_:&(),name:&str)->Result<String,Value>{mark(7)?;Ok(name.into())}
    fn design_with(&self,_:&Value,_:&())->Result<(Snapshot,exact_forma::Folding,()),Value>{
        mark(8)?;mark(9)?;mark(10)?;
        Ok((vec![],self.fold(),()))
    }
    fn design(&self,_:&Value)->Result<(Snapshot,exact_forma::Folding),Value>{
        mark(8)?;mark(9)?;mark(23)?;mark(24)?;
        Ok((vec![],self.fold()))
    }
    fn fold(&self)->exact_forma::Folding{
        use exact_forma::*;
        let n=IO.with(|x|x.borrow().kind);
        let mut f=Folding{icons:vec![],tokens:vec![]};
        let token=Token{name:"token".into(),kind:match n{3=>Kind::Duration,4=>Kind::Easing,_=>Kind::Other}};
        if n==2{f.icons.push(token)}else if n!=0{f.tokens.push(token)}
        f
    }
}
const PROTOCOL:&str="forma/1.18";
include!("reads.rs");
fn main(){
    for line in std::fs::read_to_string("read.ndjson").unwrap().lines(){
        let (request,kind,fault):(Value,u8,u8)=serde_json::from_str(line).unwrap();
        IO.with(|x|*x.borrow_mut()=Probe{kind,fault,..Probe::default()});
        let mut s=Server{asked:Cell::new(0),design:"app.forma".into(),dir:"app".into(),client:None,vocab:()};
        let out=s.handle(&request.to_string());
        IO.with(|x|println!("{}",json!([x.borrow().trace,out[0].get("error").is_some()])));
    }
}
