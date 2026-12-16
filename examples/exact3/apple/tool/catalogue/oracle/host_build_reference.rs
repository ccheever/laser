use std::{path::{Path,PathBuf},sync::atomic::{AtomicUsize,Ordering}};
type Result<T> = std::result::Result<T,String>;
type HostInputs = ();
type Command = usize;
static INDEX:AtomicUsize=AtomicUsize::new(0);
fn root()->PathBuf { PathBuf::from("/w") }
fn strings(a:&[&str])->Vec<String>{a.iter().map(|s|s.to_string()).collect()}
fn step(kind:&str,args:&[String])->Result<()>{
    let index=INDEX.fetch_add(1,Ordering::Relaxed);
    print!("{kind}");
    for arg in args {
        print!(" ");
        for b in arg.as_bytes(){print!("{b:02x}")}
    }
    println!();
    if index.to_string()==std::env::args().nth(2).unwrap(){return Err("failed".to_owned())}
    Ok(())
}
struct DeviceWrapper{digest:String}
impl DeviceWrapper {
    fn read(p:&Path)->Result<Vec<u8>>{assert_eq!(p,root());step("read",&[])?;Ok(vec![9])}
    fn publish(p:&Path,directory:&Path,b:&[u8])->Result<Self>{
        assert_eq!(p,root());assert_eq!(b,[9]);
        step("publish",&[directory.to_str().unwrap().into()])?;
        Ok(Self{digest:"digest".into()})
    }
}
fn archive_command(args:&mut Vec<String>,_:&DeviceWrapper,key:&str)->Result<Command>{
    assert_eq!(key,"digest");
    step("configure",args)?;
    Ok(args.len())
}
fn run(program:&str,args:&[String])->Result<String>{
    let mut row=vec![program.into()];
    row.extend_from_slice(args);
    step("metadata",&row)?;
    Ok(std::env::args().nth(1).unwrap())
}
mod serde_json{
    pub struct Value(String);
    pub fn from_str(s:&str)->super::Result<Value>{Ok(Value(s.into()))}
    impl std::ops::Index<&str> for Value {
        type Output=Value;
        fn index(&self,k:&str)->&Self{assert_eq!(k,"target_directory");self}
    }
    impl Value{pub fn as_str(&self)->Option<&str>{(self.0!="MISSING").then_some(&self.0)}}
}
fn run_recipe_command(p:&Path,cmd:Command,program:&str,args:&[String])->Result<String>{
    assert_eq!(cmd+1,args.len());assert_eq!(program,"cargo");assert_eq!(p,root());
    step("run",args)?;
    Ok(args[2].clone())
}
fn host_artifacts(rows:&[String])->Result<()> {step("artifacts",rows)}
include!("host_build_original.rs");
fn main(){match prepare_host(){Ok(())=>println!("done"),Err(e)=>println!("error {e}")}}
