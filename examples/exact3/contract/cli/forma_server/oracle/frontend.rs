// The pinned command decides which providers run and which exit to
// publish. The harness observes calls, including the fallback design
// text and the choice of temporary or application compilation.
use serde_json::json;
use std::cell::RefCell;
use std::path::{Path,PathBuf};
#[derive(Default)]
struct Probe {
    trace:Vec<(u8,i32)>,flags:u8,present:bool,apart:bool,fault:u8,code:i32,
    temp:bool,fallback:bool
}
thread_local!{static IO:RefCell<Probe>=RefCell::default();}
fn stage(op:u8,value:i32)->i32{
    IO.with(|x|{
        let mut p=x.borrow_mut();
        let n=if p.fault==op{p.code}else if op==9 && p.code==-2{1}else{value};
        p.trace.push((op,n));
        n
    })
}
struct ExitCode(u32);
impl ExitCode {
    const SUCCESS:Self=Self(0);
    fn from(code:u32)->Self{Self(code)}
}
macro_rules! eprintln{($($arg:tt)*)=>{{}}}
macro_rules! println{($($arg:tt)*)=>{{}}}
fn app_contract(_:&Path)->PathBuf{PathBuf::from("app.contract")}
fn design(_:&Path)->Option<PathBuf>{
    let present=IO.with(|x|x.borrow().present);
    stage(2,i32::from(present));
    present.then(||PathBuf::from("app.forma"))
}
fn read_to_string(_:&Path)->Result<String,String>{
    if stage(3,0)<0{return Err("read".into());}
    Ok("explicit".into())
}
fn fmt(_:&Path,_:&str,_:bool)->ExitCode{ExitCode(stage(4,0) as u32)}
fn eval(_:&(),_:&str)->ExitCode{ExitCode(stage(15,0) as u32)}
fn ir(_:&str,_:&App,_:&())->String{stage(16,0);"ir".into()}
fn write(_:&String,s:String)->Result<(),String>{
    assert_eq!(s,"ir\n");
    if stage(17,0)<0{Err("write".into())}else{Ok(())}
}
#[derive(Default)]
struct App{tokens:Vec<()>,packages:Vec<()>,inline:bool,failed:bool}
fn params()->App{
    let f=IO.with(|x|x.borrow().flags);
    stage(1,i32::from(f));
    App{tokens:vec![();(f&1) as usize],packages:vec![();((f>>1)&1) as usize],
        inline:f&4!=0,failed:f&8!=0}
}
fn fold(op:u8)->Result<(),()>{if stage(op,0)<0{Err(())}else{Ok(())}}
fn admission(src:&str,_:&(),app:Option<PathBuf>)->Result<Vec<()>,String>{
    IO.with(|x|{let mut p=x.borrow_mut();p.temp=app.is_none();p.fallback=src=="forma app\n";});
    match stage(12,0){n if n<0=>Err("build".into()),n=>Ok(vec![();n as usize])}
}
include!("frontend_body.rs");
fn main(){
    for line in std::fs::read_to_string("frontend.ndjson").unwrap().lines(){
        let (verb,flags,present,apart,out,fault,code):(String,u8,bool,bool,bool,u8,i32)=serde_json::from_str(line).unwrap();
        IO.with(|x|*x.borrow_mut()=Probe{flags,present,apart,fault,code,..Probe::default()});
        let rest=if out{vec!["-o".to_string(),"out".to_string()]}else{vec![]};
        let result=run(&verb,&rest,apart);
        IO.with(|x|{
            let p=x.borrow();
            std::println!("{}",json!([p.trace,result.0,p.temp,p.fallback]));
        });
    }
}
