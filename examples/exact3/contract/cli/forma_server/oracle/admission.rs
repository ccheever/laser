// Execute the actual admission bodies with a recorded file host
// and compilation results. The only paths are logical test paths.
use std::cell::RefCell;
use std::path::{Path,PathBuf};
use serde_json::json;
#[derive(Default)]
struct Probe { trace:Vec<(u8,usize,i32)>, fault:u8, at:usize, errors:Vec<u8>, cleanup:bool }
thread_local!{static IO:RefCell<Probe>=RefCell::default();}
fn stage(op:u8,index:usize,value:i32)->std::io::Result<()>{
    IO.with(|x|{
        let mut p=x.borrow_mut();
        let n=if p.fault==op && p.at==index{-1}else{value};
        p.trace.push((op,index,n));
        if n<0{Err(std::io::Error::other("operation"))}else{Ok(())}
    })
}
fn index(path:&Path)->usize{path.file_name().unwrap().to_str().unwrap()[1..].parse().unwrap()}
fn remove_dir_all(_: &Path)->std::io::Result<()>{
    let op=IO.with(|x|{let mut p=x.borrow_mut();if p.cleanup{14}else{p.cleanup=true;4}});
    stage(op,0,0)
}
fn create_dir_all(dir:&Path)->std::io::Result<()>{
    if dir.ends_with("assets"){stage(11,current(),0)}else{stage(5,0,0)}
}
fn current()->usize{IO.with(|x|x.borrow().trace.last().unwrap().1)}
fn write(path:PathBuf,data:impl AsRef<[u8]>)->std::io::Result<()>{
    if path.ends_with("app.contract"){
        assert_eq!(data.as_ref(),b"component App\n  view\n    column\n");stage(7,0,0)
    }else if path.ends_with("app.forma"){stage(6,0,0)}
    else{stage(12,index(&path),0)}
}
fn regular(from:&Path)->bool{stage(9,index(from),1).is_ok()}
fn read(path:&Path)->std::io::Result<Vec<u8>>{stage(10,index(path),0)?;Ok(vec![])}
mod contract_lower{
    pub mod icons {
        use super::super::*;
        pub fn read_confined(path:&Path,_:&Path)->std::io::Result<Vec<u8>>{stage(8,index(path),0)?;Ok(vec![])}
    }
}
struct Span{line:u32,col:u32}
struct Diagnostic{file:Option<String>,span:Span,id:String,message:String}
fn compile(op:u8)->Result<(),Vec<Diagnostic>>{
    let flags=IO.with(|x|x.borrow().errors.clone());
    stage(op,0,flags.len() as i32).unwrap();
    if flags.is_empty(){return Ok(());}
    Err(flags.iter().enumerate().map(|(i,f)|Diagnostic{
        file:match f{0=>None,1=>Some("path/app.forma".into()),_=>Some("app.contract".into())},
        span:Span{line:i as u32,col:2},id:"problem".into(),message:"refused".into()
    }).collect())
}
mod contract{
    use super::*;
    pub struct CompileSession;
    impl CompileSession{
        pub fn new()->Self{stage(1,0,0).unwrap();Self}
        pub fn set_design_overlay(&mut self,overlay:Option<(PathBuf,String)>){assert!(overlay.is_some());stage(2,0,0).unwrap();}
        pub fn compile_path_all(&self,_:&Path,_:bool)->Result<(),Vec<Diagnostic>>{compile(3)}
    }
    pub fn compile_path_all(_:&Path,_:bool)->Result<(),Vec<Diagnostic>>{compile(13)}
}
include!("admit.rs");
fn main(){
    for line in std::fs::read_to_string("admit.ndjson").unwrap().lines(){
        let (app,flags,fault,at,errors):(u8,Vec<u8>,u8,usize,Vec<u8>)=serde_json::from_str(line).unwrap();
        IO.with(|x|*x.borrow_mut()=Probe{fault,at,errors,..Probe::default()});
        let names=(0..flags.len()).map(|i|format!("i{i}")).collect::<Vec<_>>();
        let svgs=names.iter().zip(flags).map(|(n,f)|(PathBuf::from(n),n.as_str(),(f!=0).then(||PathBuf::from("pack")))).collect::<Vec<_>>();
        let result=if app==2{admission_with_overlay("text",&svgs,Some(("app.contract".into(),"look.design".into())))}
            else{admission("text",&svgs,(app==1).then(||"app.contract".into()))};
        let indices=result.as_ref().map(|ds|ds.iter().map(|d|d.1).collect::<Vec<_>>()).ok();
        IO.with(|x|println!("{}",json!([x.borrow().trace,indices])));
    }
}
