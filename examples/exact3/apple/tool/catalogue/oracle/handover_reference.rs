use std::path::{Path,PathBuf};
use std::os::unix::ffi::OsStrExt;
type Result<T>=std::result::Result<T,String>;
struct Failure;
impl Failure{fn environment(s:String)->String{s}}
struct Catalogue;
impl Catalogue{
    fn load(_:bool)->Result<Self>{print!("4");Ok(Self)}
    fn read(&self,_:bool)->Result<PathBuf>{Ok("keyed".into())}
}
fn names(_:bool)->(&'static str,&'static str,&'static str){("device","iphoneos","cache:apple-device")}
fn declared(_:&str)->bool{true}
fn root()->PathBuf{std::env::args().nth(2).unwrap().into()}
fn tier_prebuilt(_:bool)->Option<PathBuf>{
    print!("1");
    (std::env::args().nth(2).unwrap()!="absent").then(||PathBuf::from("private"))
}
fn private_prebuilt(p:&Path)->Result<Option<PathBuf>>{
    print!("2");
    match std::env::args().nth(2).unwrap().as_str(){
        "missing"=>Ok(None),
        "error"=>Err("stamp".into()),
        _=>Ok(Some(p.into()))
    }
}
include!("handover_original.rs");
fn main(){
    let args=std::env::args().collect::<Vec<_>>();
    match args[1].as_str(){
        "path"=>for b in fixture_directory(&args[3]).as_os_str().as_bytes(){print!("{b:02x}")},
        "ratio"=>print!("{}/{}",args[2],args[3]),
        "read"=>match read(false){
            Err(_)=>print!("5"),
            Ok(p) if p==Path::new("private")=>print!("3"),
            Ok(_)=>()
        },
        _=>unreachable!()
    }
}
