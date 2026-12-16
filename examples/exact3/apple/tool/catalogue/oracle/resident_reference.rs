//! Instrument only the requested operating system operations and external providers.
use std::path::{Path,PathBuf};
type Result<T>=std::result::Result<T,Box<dyn std::error::Error>>;
fn case()->String {std::env::args().nth(1).unwrap()}
fn event(n:u32,path:&Path)->std::io::Result<()> {
    println!("{n} {}",path.display());
    if case()==format!("fail{n}") {return Err(std::io::Error::other("not available"));}
    Ok(())
}
mod fs {
    use super::*;
    pub struct OpenOptions;
    pub struct File;
    pub enum TryLockError {WouldBlock,Error(std::io::Error)}
    impl OpenOptions {
        pub fn new()->Self {Self}
        pub fn create(self,on:bool)->Self {assert!(on);self}
        pub fn truncate(self,on:bool)->Self {assert!(!on);self}
        pub fn write(self,on:bool)->Self {assert!(on);self}
        pub fn open(self,path:PathBuf)->std::io::Result<File> {event(1,&path)?;Ok(File)}
    }
    impl File {
        pub fn try_lock(&self)->std::result::Result<(),TryLockError> {
            event(2,Path::new("try")).map_err(TryLockError::Error)?;
            if matches!(case().as_str(),"wait"|"fail4") {return Err(TryLockError::WouldBlock)}
            Ok(())
        }
        pub fn lock(&self)->std::io::Result<()> {event(4,Path::new("block"))}
    }
    pub fn remove_file(path:PathBuf)->std::io::Result<()> {
        event(6,&path)?;
        if case()=="verified" {Ok(())}
        else {Err(std::io::Error::from(std::io::ErrorKind::NotFound))}
    }
    pub fn write(path:PathBuf,bytes:&[u8])->std::io::Result<()> {
        assert!(bytes.is_empty());
        event(33,&path)
    }
}
mod store {
    use super::*;
    pub fn lock(p:&Path)->std::io::Result<()> {event(5,p)}
    pub fn remove_if_present(p:&Path)->std::io::Result<()> {event(7,p)}
}
mod catalogue {
    use super::*;
    struct DeviceWrapper;
    struct Cargo;
    impl Cargo {
        fn env(&mut self,k:&str,v:impl AsRef<std::ffi::OsStr>){
            println!("env {k} {}",v.as_ref().to_str().unwrap());
        }
    }
    struct Output {stderr:Vec<u8>,stdout:Vec<u8>}
    fn archive_path(_: &Path,_:&[String])->Result<PathBuf> {
        Ok(if case()=="missing-name" {"/"} else {"build//lib.a/."}.into())
    }
    fn archive_directory(_: &Path,_:&[String])->Result<PathBuf> {Ok("area/".into())}
    fn cargo_options_end(args:&[String])->usize {args.len()}
    fn archive_command(_: &mut Vec<String>,_: &DeviceWrapper,_:&str)->Result<Cargo> {Ok(Cargo)}
    fn run_recipe_output(_: &Path,_:Cargo,_:&str,args:&[String])->Result<Output> {
        assert_eq!(args.last().unwrap(),"--message-format=json");
        event(8,Path::new("cargo"))?;
        Ok(Output{stderr:b"conf".to_vec(),stdout:b"result".to_vec()})
    }
    fn cargo_configuration(value:&str)->Result<Vec<PathBuf>> {
        assert_eq!(value,"conf");
        event(9,Path::new("configuration"))?;
        Ok(vec!["loaded".into()])
    }
    fn archive_fresh(p:&Path,value:&str)->Option<bool> {
        assert_eq!(value,"result");
        event(10,p).ok()?;
        Some(matches!(case().as_str(),"verified"|"fresh"|"fail12"))
    }
    include!("resident_original.rs");
    pub(super) fn run()->Result<()> {
        let key=if case()=="empty" {""} else {"a/π"};
        let home=if case()=="home" {Some(Path::new("home"))} else {None};
        let (path,fresh,inputs)=compile_resident_with(Path::new("workspace"),vec![],&DeviceWrapper,
            key,Path::new("work"),home,||println!("3 waiting"),|_,dst|{
                event(if matches!(case().as_str(),"verified"|"fresh"|"fail12"){12}else{11},dst)?;
                Ok(u64::MAX)
            })?;
        assert_eq!(inputs.configuration,vec![PathBuf::from("loaded")]);
        println!("ok {} {}",path.display(),fresh);
        println!("marker {}",inputs.marker().display());
        inputs.verify()
    }
}
fn main() {
    if let Err(e)=catalogue::run(){println!("error {e}");}
}
