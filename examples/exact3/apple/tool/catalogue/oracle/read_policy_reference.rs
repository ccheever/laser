//! Record OS requests, snapshots and first failure from ReadFiles.
use std::{cell::RefCell,path::{Path,PathBuf}};
use std::os::unix::ffi::OsStrExt;
type Result<T>=std::result::Result<T,Box<dyn std::error::Error>>;
fn hex(b:&[u8])->String {b.iter().map(|v|format!("{v:02x}")).collect()}
fn record(role:&str,path:&Path) {println!("{role}:{}",hex(path.as_os_str().as_bytes()));}
fn observation(role:&str,p:&Path,step:usize)->std::io::Result<()> {
    record(role,p);
    if std::env::args_os().nth(2).unwrap()==step.to_string().as_str() {
        return Err(std::io::Error::other(format!("{role} failed")));
    }
    Ok(())
}
mod fs {
    use super::*;
    pub fn canonicalize(p:&Path)->std::io::Result<PathBuf> {
        record("parent",p);
        let value=if p==Path::new("/alias") || p==Path::new("/real") {"/real"}
            else if p==Path::new("relative") {"/root/relative"} else {return Err(std::io::Error::other("absent"))};
        println!("canonical:{value}");
        Ok(value.into())
    }
    pub fn read(p:&Path)->std::io::Result<Vec<u8>> {observation("read",p,2)?;Ok(b"content".to_vec())}
}
mod original {
    use super::*;
    struct Snapshot {paths:Vec<PathBuf>,value:u32}
    impl Snapshot {
        fn present(&self)->impl Iterator<Item=&Path> {self.paths.iter().map(|p|p.as_path())}
        fn first_changed(&self)->Result<Option<PathBuf>> {
            println!("files:{}",self.value);
            match self.value {0=>Err("file check failed".into()),1=>Ok(None),_=>Ok(Some("file".into()))}
        }
    }
    struct Dirs(u32);
    impl Dirs {
        fn first_changed(&mut self)->std::io::Result<Option<PathBuf>> {
            println!("dirs:{}",self.0);
            match self.0 {0=>Err(std::io::Error::other("directory failed")),1=>Ok(None),_=>Ok(Some("directory".into()))}
        }
    }
    struct ReadFiles {
        snapshot:RefCell<Snapshot>,
        dirs:RefCell<Dirs>,
        cargo_home:Option<PathBuf>,
        ancestor_cargo_home:Option<PathBuf>,
        cargo_home_configs:RefCell<Vec<(String,Vec<u8>)>>,
    }
    impl ReadFiles {
        fn watch(&self,p:&Path)->std::io::Result<()> {observation("watch",p,1)}
        fn watch_config_chain(&self,p:&Path)->std::io::Result<()> {observation("chain",p,3)}
    }
    include!("read_original.rs");
    pub(super) fn run()->Result<()> {
        let args=std::env::args_os().skip(1).map(PathBuf::from).collect::<Vec<_>>();
        let mode=args[0].to_str().unwrap();
        let n=args[1].to_str().unwrap().parse::<usize>()?;
        let entry=ReadFiles{
            snapshot:RefCell::new(Snapshot{paths:args[2..2+n.min(args.len()-2)].to_vec(),value:(n%3) as u32}),
            dirs:RefCell::new(Dirs((n/3) as u32)),
            cargo_home:args.get(3).cloned(),
            ancestor_cargo_home:args.get(4).cloned(),
            cargo_home_configs:Default::default(),
        };
        if mode=="read" {
            let bytes=entry.read(&args[2])?;
            assert_eq!(bytes,b"content");
            for (name,data) in entry.cargo_home_configs.borrow().iter() {
                assert_eq!(data,&bytes);
                println!("frozen:{name}");
            }
        } else if mode=="check" {
            entry.unchanged()?;
        } else {
            entry.configured(&args[2+n..])?;
        }
        Ok(())
    }
}
fn main(){
    match original::run() {
        Ok(())=>println!("ok:"),
        Err(e)=>println!("error:{}",e)
    }
}
