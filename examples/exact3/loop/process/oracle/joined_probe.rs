#![allow(dead_code,unused_imports)]
#[path="mainabi/combined.rs"] mod combined;
#[path="mainabi/process.rs"] mod proc;
#[path="nestedabi/nested.rs"] mod nested;
#[path="hashabi/digest.rs"] mod digest_k;
use std::path::Path;
mod k {pub mod ffi {
    pub use crate::proc::ffi::lo_process_step;
    pub use crate::nested::ffi::lo_process_includes;
}}
fn check(root:&Path,home:Option<&Path>)->Result<String,String>{
    // DRIVER
}
fn main(){
    assert_eq!(combined::ffi::lo_test_records().unwrap(),0);
    let root=std::env::current_dir().unwrap().join("testroot");
    let path=root.join(".cargo");
    std::fs::create_dir_all(&path).unwrap();
    std::fs::write(path.join("config.toml"),"include='child'").unwrap();
    std::fs::write(path.join("child"),"foo=1").unwrap();
    let a=check(&root,None).unwrap();
    assert_eq!(a.len(),64);
    std::fs::write(path.join("child"),"foo=2").unwrap();
    let b=check(&root,None).unwrap();
    assert_ne!(a,b);
    std::fs::write(path.join("child"),"foo=1").unwrap();
    assert_eq!(a,check(&root,None).unwrap());
    println!("Record probe and three joined include traversals passed.");
}
