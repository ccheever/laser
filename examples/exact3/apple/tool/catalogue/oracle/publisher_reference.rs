//! Run the pinned publication loop against scripted filesystem and compiler completions.
#![allow(dead_code,unused_variables)]
use std::{path::{Path,PathBuf},io};
type Result<T>=std::result::Result<T,String>;
fn mode()->String{std::env::args().nth(1).unwrap()}
fn is(s:&str)->bool{mode()==s}
fn event(label:&str)->io::Result<()> {
    println!("op {label}");
    if is(label){Err(io::Error::other("failure"))}else{Ok(())}
}
fn check(label:&str)->Result<()> {event(label).map_err(|e|e.to_string())}
fn root()->PathBuf{"/workspace".into()}
fn exists(_: &Path)->bool {println!("op exists");is("read")||is("hit")}
fn local()->bool {matches!(mode().as_str(),"bypass"|"handoff"|"force"|"time")}
fn clock()->std::time::SystemTime{
    println!("op time");
    if is("time"){std::time::UNIX_EPOCH-std::time::Duration::from_secs(1)}
    else{std::time::UNIX_EPOCH+std::time::Duration::from_nanos(17)}
}
fn check_compiler_inputs(_: &str,_:&Path,_:&Path,_:impl Fn(&Path)->bool)->Result<()> {
    check("audit")
}
fn force_build_directory(_: &mut Vec<String>,_: &str){println!("op force");}
struct Entry {args:Vec<String>,archive:PathBuf,key:String}
struct Catalogue {entries:Vec<Entry>,directory:PathBuf,key:String,scratch:PathBuf,inputs:Inputs}
impl Catalogue {
    fn read(&self,_:bool)->Result<PathBuf>{check("read")?;Ok(self.directory.clone())}
}
struct Inputs {snapshot:Snapshot,bypass:Option<&'static str>}
impl Inputs {
    fn covers(&self,_:&str,_:&Path)->bool{true}
    fn verify_archive(&self,_:&str,_:&str)->Result<()>{check("verify_archive")}
}
struct Snapshot;
impl Snapshot {fn verify(&self)->Result<()>{check("verify")}}
mod fs {
    use super::*;
    pub fn create_dir_all(p:&Path)->io::Result<()> {
        event(if p==Path::new("/cache"){"parent"}else{"copy_parent"})
    }
    pub fn create_dir(_: &Path)->io::Result<()>{event("create")}
    pub fn write(p:PathBuf,data:&str)->io::Result<()> {
        println!("stamp {} {data}",p.display());
        event("stamp")
    }
}
struct Dir(&'static str);
impl Dir {
    fn file_name(&self)->std::ffi::OsString {self.0.into()}
    fn path(&self)->PathBuf {Path::new("/scratch").join(self.0)}
}
fn enumerate(_:PathBuf)->io::Result<std::vec::IntoIter<io::Result<Dir>>> {
    event("list")?;
    Ok(vec![Err(io::Error::other("ignored")),Ok(Dir("key")),Ok(Dir("old")),Ok(Dir("older"))].into_iter())
}
mod prebuilt {pub struct Building(pub std::path::PathBuf);}
mod store {
    use super::*;
    pub struct Store;
    pub struct Publication;
    pub fn lock(_:&Path)->io::Result<()> {event("lock")}
    pub fn remove_if_present(path:&Path)->io::Result<()> {
        let label=if path.ends_with("final.building"){"pending"}else if path.ends_with("key"){"reset"}
                  else if path.ends_with("old"){"cleanup"}else{"older"};
        event(label)
    }
    pub fn activate_catalogue(_:&Path,p:&Path)->Result<()> {
        println!("activate {}",p.display());check("activate")
    }
    pub fn build_into(_:&Path,build:impl FnOnce()->Result<PathBuf>)->Result<()> {
        check("local")?;
        build()?;
        Ok(())
    }
    impl Store {pub fn publication(&self,_:&str)->Publication{Publication}}
    impl Publication {
        pub fn restore(&self,key:&str,_:&Path,build:impl FnOnce()->Result<PathBuf>)->Result<bool>{
            check("restore")?;
            if is("restored")||key=="second" {return Ok(true)}
            build()?;
            Ok(false)
        }
        pub fn commit(&self,_:&str,_:&Path)->Result<()> {check("commit")}
    }
}
mod recipe_runner {
    use super::*;
    pub fn job_limit()->Result<usize>{check("jobs")?;Ok(1)}
    pub fn run<T>(entries:&[Entry],jobs:usize,execute:impl Fn(&Entry,usize)->Result<T>)->Result<Vec<T>>{
        check("run")?;
        entries.iter().map(|entry|execute(entry,jobs)).collect()
    }
}
include!("publisher_original.rs");
fn main() {
    let sim=std::env::args().nth(2).unwrap()=="1";
    let make=|key:&str| {
        let mut args=vec!["-p","pkg","--target","host","--target-dir","target/skelios/rust"];
        if is("no-dir"){args.truncate(4)}
        if is("no-name"){args[5]=".."}
        let archive=if is("outside"){"/other/lib.a"}else{"/workspace/target/skelios/rust/lib.a"};
        Entry {key:key.into(),archive:archive.into(),args:args.into_iter().map(String::from).collect()}
    };
    let entries=if is("none"){vec![]}else if is("two"){vec![make("first"),make("second")]}else{vec![make("first")]};
    let catalogue=Catalogue{entries,directory:"/cache/final".into(),key:"key".into(),scratch:"/scratch".into(),
        inputs:Inputs{snapshot:Snapshot,bypass:local().then_some("external")}};
    let handoff=(is("handoff")||is("keyed-handoff")).then(||Path::new("/private"));
    let result=publish_with_compiler(sim,catalogue,handoff,
        ||{check("open")?;Ok(store::Store)},if is("fixed"){Some(2)}else{None},
        |args,jobs|{
            println!("compile {} {jobs}",flag(args,"--target-dir").unwrap());
            check("compile")?;
            Ok(String::new())
        });
    match result {Ok(p)=>println!("ok {}",p.display()),Err(e)=>println!("error {e}")}
}
