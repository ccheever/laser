//! Substitute filesystem observations under the original chain traversal.
use std::{cell::RefCell,io,path::{Path,PathBuf},os::unix::ffi::OsStrExt};
fn record(name: &str, path: &Path) {
    let bytes=path.as_os_str().as_bytes();
    println!("{name}:{}",bytes.iter().map(|b|format!("{b:02x}")).collect::<String>());
}
fn cwd()->io::Result<PathBuf> {
    let dir=PathBuf::from("/root/test");
    record("cwd",&dir);
    Ok(dir)
}
mod fs {
    use super::*;
    pub struct Meta(u8);
    impl Meta {
        pub fn file_type(&self)->&Self {self}
        pub fn is_dir(&self)->bool {self.0==2}
        pub fn is_symlink(&self)->bool {self.0==3}
    }
    pub fn symlink_metadata(p:&Path)->io::Result<Meta> {
        record("meta",p);
        let name=p.file_name().unwrap().as_bytes();
        Ok(Meta(match name {b"config"|b"f"=>1,b"link"|b"other"=>3,_=>2}))
    }
    pub fn read_link(p:&Path)->io::Result<PathBuf> {
        let i=if p.ends_with("link"){2}else{3};
        let target=PathBuf::from(std::env::args_os().nth(i).unwrap());
        record("target",&target);
        Ok(target)
    }
}
struct Dirs;
impl Dirs {
    fn watch_symlink(&mut self,p:&Path)->io::Result<()> {record("link",p);Ok(())}
    fn watch(&mut self,p:&Path)->io::Result<()> {record("dir",p);Ok(())}
}
struct ReadFiles {dirs:RefCell<Dirs>}
impl ReadFiles {
    fn watch(&self,p:&Path)->io::Result<()> {record("file",p);Ok(())}
}
include!("chain_original.rs");
fn main() {
    let path=PathBuf::from(std::env::args_os().nth(1).unwrap());
    let r=ReadFiles{dirs:RefCell::new(Dirs)};
    match r.watch_config_chain(&path) {
        Ok(())=>println!("ok:"),
        Err(e)=>{assert_eq!(e.kind(),io::ErrorKind::InvalidInput);println!("error:{e}");}
    }
}
