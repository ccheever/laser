//! Simulated filesystem completions at the I/O edges of publish_wrapper.
//! Use a real fresh temporary directory for every probe invocation.
use std::{cell::RefCell, path::{Path,PathBuf}, os::unix::fs::PermissionsExt};
use sha2::{Digest,Sha256};
type Result<T>=std::result::Result<T,Box<dyn std::error::Error>>;
thread_local! {
    static CASE:RefCell<String>=Default::default();
}
fn case()->String {CASE.with(|s|s.borrow().clone())}
fn emit(code:u32,p:&Path) {
    println!("{code} {}",p.display());
}
fn op(code:u32,p:&Path)->std::io::Result<()> {
    emit(code,p);
    if case()==format!("fail{code}") {return Err(std::io::Error::other("injected I/O"));}
    Ok(())
}
mod store {
    use super::*;
    pub fn lock(p:&Path)->std::io::Result<std::fs::File> {
        op(2,p)?;
        let file=std::fs::File::create(p)?;
        file.lock()?;
        Ok(file)
    }
    pub fn remove_if_present(p:&Path)->std::io::Result<()> {
        op(4,p)?;
        if p.exists() {std::fs::remove_dir_all(p)?;}
        Ok(())
    }
}
mod prebuilt {
    use super::*;
    pub struct Building(pub PathBuf);
    impl Drop for Building {
        fn drop(&mut self) {
            if op(9,&self.0).is_ok() {let _=std::fs::remove_dir_all(&self.0);}
        }
    }
}
fn probe_exists(p:&Path)->std::io::Result<bool> {
    op(3,p)?;
    p.try_exists()
}
mod fs {
    use super::*;
    pub use std::fs::Permissions;
    pub fn create_dir_all(p:&Path)->std::io::Result<()> {op(1,p)?;std::fs::create_dir_all(p)}
    pub fn create_dir(p:&Path)->std::io::Result<()> {op(5,p)?;std::fs::create_dir(p)}
    pub fn write(p:&Path,b:&[u8])->std::io::Result<()> {op(6,p)?;std::fs::write(p,b)}
    pub fn set_permissions(p:&Path,m:Permissions)->std::io::Result<()> {
        op(7,p)?;
        println!("mode {}",m.mode());
        std::fs::set_permissions(p,m)
    }
    pub fn hard_link(p:PathBuf,d:&Path)->std::io::Result<()> {
        op(8,&p)?;
        emit(18,d);
        std::fs::hard_link(p,d)
    }
    pub fn symlink_metadata(p:&Path)->std::io::Result<std::fs::Metadata> {
        op(10,p)?;
        let meta=std::fs::symlink_metadata(p)?;
        println!("meta {} {}",meta.is_file(),meta.permissions().mode());
        Ok(meta)
    }
    pub fn read(p:impl AsRef<Path>)->std::io::Result<Vec<u8>> {
        let p=p.as_ref();
        if p.ends_with("toolchain/device/remap-rustc") {
            op(16,p)?;
            return Err(std::io::Error::other("injected I/O"))
        }
        op(11,p)?;
        let bytes=std::fs::read(p)?;
        println!("bytes {}",hex(&bytes));
        Ok(bytes)
    }
}
fn hex(s:&[u8])->String {s.iter().map(|b|format!("{b:02x}")).collect()}
mod catalogue {
    use super::*;
    include!("wrapper_original.rs");
}
fn main() {
    use std::os::unix::ffi::OsStrExt;
    let name=std::env::args().nth(1).unwrap();
    CASE.with(|x|*x.borrow_mut()=name.clone());
    let root=match name.as_str() {
        "invalid"=>Path::new(std::ffi::OsStr::from_bytes(b"/bad\xff")),
        "quote"=>Path::new("a'b''c/猫"),
        _=>Path::new("root"),
    };
    if name=="read" {
        println!("error {}",catalogue::DeviceWrapper::read(root).unwrap_err());
        return;
    }
    if name=="config" {
        println!("error {}",catalogue::bad_config());
        return;
    }
    let script=match name.as_str() {
        "header"=>&b"#!/bin/sh"[..],
        "wrong"=>&b"#!/bin/no\nx"[..],
        "body"=>&b"#!/bin/sh\n\xff\x00\n"[..],
        _=>&b"#!/bin/sh\nexit 0\n"[..],
    };
    let dir=Path::new("cache/");
    if matches!(name.as_str(),"hit"|"extra-mode"|"file"|"mode"|"different"|"short"|"link") {
        let snapshot=catalogue::DeviceWrapper::publish(root,dir,script).unwrap().path;
        println!("ready");
        match name.as_str() {
            "file"=>{std::fs::remove_file(&snapshot).unwrap();std::fs::create_dir(&snapshot).unwrap();}
            "link"=>{
                std::fs::rename(&snapshot,"cache/old").unwrap();
                std::os::unix::fs::symlink("old",&snapshot).unwrap();
            }
            "mode"=>std::fs::set_permissions(&snapshot,std::fs::Permissions::from_mode(0o755)).unwrap(),
            "extra-mode"=>std::fs::set_permissions(&snapshot,std::fs::Permissions::from_mode(0o1555)).unwrap(),
            "different"|"short"=>{
                let mut data=std::fs::read(&snapshot).unwrap();
                if name=="different" {data[2]^=1;} else {data.pop();}
                std::fs::remove_file(&snapshot).unwrap();
                std::fs::write(&snapshot,data).unwrap();
                std::fs::set_permissions(&snapshot,std::fs::Permissions::from_mode(0o555)).unwrap();
            }
            _=>{}
        }
    }
    match catalogue::DeviceWrapper::publish(root,dir,script) {
        Ok(row)=>println!("ok {}",row.digest),
        Err(e)=>println!("error {e}"),
    }
}
