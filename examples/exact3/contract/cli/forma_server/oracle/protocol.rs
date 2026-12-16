// Observe the pin's handle function at its method boundaries. A stub
// produces a marker, so the real handle chooses presentation and errors.
use serde_json::{json,Value};
type Answer=Result<Value,Value>;
struct Server { asked: std::cell::Cell<u64>, design:String, refuse:bool }
fn mark(action:u32)->Answer {Ok(json!({"action":action}))}
mod forma_import {
    use super::*;
    include!("marks.rs");
    pub fn plan(_: &Value,_:Option<&str>,_:&[String])->Answer{mark(12)}
}
mod forma_history {
    use super::*;
    pub fn compare(_: &Value)->Answer{mark(10)}
    pub fn revert_plan(_: &Value,_:&[String])->Answer{mark(11)}
}
impl Server {
    fn hello(&self,r:&Value)->Answer{Ok(json!({"action":1,"paths":r["paths"]==json!(true)}))}
    fn describe(&self,_:&Value)->Answer{mark(2)}
    fn answer(&self,n:u32)->Answer{
        if self.refuse{Err(json!({"action":n}))}else{mark(n)}
    }
    fn resolve(&self,_:&Value)->Answer{self.answer(3)}
    fn explain(&self,_:&Value)->Answer{self.answer(4)}
    fn uses(&self,_:&Value)->Answer{self.answer(5)}
    fn present(&self,mut v:Value)->Value{v["present"]=json!(true);v}
    fn transaction(&self,_:&Value,write:bool)->Answer{assert!(!write);mark(6)}
    fn scrub_fold(&self,_:&Value)->Answer{mark(7)}
    fn commit_reply(&self,_:&Value,reply:impl Fn(Answer)->Value,undo:bool)->Vec<Value>{
        vec![reply(mark(if undo{9}else{8}))]
    }
    fn read_files(&self,missing:bool)->Result<Vec<String>,Value>{
        assert!(missing); Ok(vec![])
    }
    fn texts(&self)->Result<Vec<(String,String)>,Value>{Ok(vec![])}
    fn export(&self,_:&Value)->Answer{mark(13)}
}
include!("handle.rs");
fn main(){
    let mut server=Server{asked:std::cell::Cell::new(0), design:"app.forma".into(),refuse:false};
    for line in std::fs::read_to_string("protocol.ndjson").unwrap().lines(){
        let s:String=serde_json::from_str(line).unwrap();
        server.refuse=false;
        let got=server.handle(&s).remove(0);
        server.refuse=true;
        let failed=server.handle(&s).remove(0);
        let tag=match got["id"]{
            Value::Null=>7,Value::Object(_)=>3,Value::Array(_)=>1,Value::String(_)=>6,
            Value::Bool(true)=>8,Value::Bool(false)=>12,Value::Number(_)=>9
        };
        println!("{}",json!([got["ok"]["action"].as_u64().unwrap_or_default(),tag,
            failed["error"]["present"]==true,got["ok"]["present"]==true,got["ok"]["paths"]==true,
            got["error"]["message"].as_str().unwrap_or("")]));
    }
}
