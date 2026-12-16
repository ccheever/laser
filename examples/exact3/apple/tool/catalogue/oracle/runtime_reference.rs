use std::{env, path::{Path,PathBuf}, os::unix::ffi::{OsStringExt,OsStrExt},process::Command,ffi::OsString};
type Result<T>=std::result::Result<T,String>;
mod inputs { pub const LOADER:&str="DYLD_FALLBACK_LIBRARY_PATH"; }
fn run_recipe_command(_: &Path, command:Command,_:&str,_:&[String])->Result<String>{
    let (_,value)=command.get_envs().find(|(k,_)|*k==inputs::LOADER).unwrap();
    Ok(match value {None=>"01".into(),Some(s)=>format!("02{}",hex(s.as_bytes()))})
}
struct Catalogue{directory:PathBuf,inputs:Inputs,key:String}
struct Inputs{bypass:Option<&'static str>,snapshot:Snapshot}
struct Snapshot;
struct Failure;
impl Failure{fn environment(_:String)->String{"bypass".into()}}
fn verify(_:&Path,_:bool,_:&str)->Result<()>{
    print!("1");
    if env::args().nth(2).unwrap()=="stamp"{return Err("err".into())}
    Ok(())
}
impl Snapshot{fn verify(&self)->Result<()>{
    print!("2");
    if env::args().nth(2).unwrap()=="snapshot"{return Err("err".into())}
    Ok(())
}}
fn hex(bytes:&[u8])->String{bytes.iter().map(|c|format!("{c:02x}")).collect()}
fn decode(arg:&str)->Vec<u8>{(0..arg.len()).step_by(2).map(|i|u8::from_str_radix(&arg[i..i+2],16).unwrap()).collect()}
include!("runtime_original.rs");
fn main(){
    let raw:Vec<_>=env::args().skip(2).map(|a|a).collect();
    match env::args().nth(1).unwrap().as_str(){
        "loader"=>{
            let paths:Vec<_>=raw.iter().map(|v|PathBuf::from(OsString::from_vec(decode(v)))).collect();
            match run_catalogue_command(Path::new("."),Command::new("cargo"),"cargo",&[],&paths){
                Ok(v)=>print!("{v}"),Err(e)=>print!("03{}",hex(e.as_bytes()))
            }
        }
        "args"=>{
            let a:Vec<_>=raw.into_iter().map(|s|String::from_utf8(decode(&s)).unwrap()).collect();
            let (name,args)=a.split_first().unwrap();
            let value=flag(args,name).map(|v|hex(v.as_bytes())).unwrap_or("-".to_owned());
            print!("{value}");
            for config in recipe_configs(args){print!(" {}",hex(config.as_bytes()))}
        }
        "read"=>{
            let inputs=Inputs{bypass:(raw[0]=="bypass").then_some("bypass"),snapshot:Snapshot};
            let c=Catalogue{directory:"out".into(),inputs,key:"key".into()};
            match c.read(false){Ok(_)=>print!("3"),Err(v) if v=="bypass"=>print!("4"),Err(_)=>print!("5")}
        }
        _=>unreachable!()
    }
}
