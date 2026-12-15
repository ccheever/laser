use super::common::*;
use super::literal;

pub fn replay(){
    for count in [0,1,31,32,33,65] {
        let f=Fixture::new();
        let mut store=f.open();
        let blobs=f.dir.path().join("blobs");
        std::fs::create_dir(&blobs).unwrap();
        for n in 0..count {
            std::fs::write(blobs.join(format!("{n:064x}")),[]).unwrap();
        }
        let removed=store.prune_unreferenced().unwrap();
        println!("del_expect_sweep(count: {count},expected: {removed})");
    }
    for s in ["a".repeat(64),"f".repeat(65),"0".repeat(63),"A".repeat(64),"0".repeat(64)]{
        let f=Fixture::new();
        let mut store=f.open();
        let blobs=f.dir.path().join("blobs");
        std::fs::create_dir(&blobs).unwrap();
        std::fs::write(blobs.join(&s),[]).unwrap();
        let removed=store.prune_unreferenced().unwrap();
        println!("del_digest_name({})=={}",literal(s.as_bytes()),removed==1);
    }
}

#[allow(dead_code)]
mod original {include!(env!("DIRECTORY"));}
pub fn directory(){
    use std::{fs,os::unix::ffi::OsStrExt};
    use original::Directory;
    let tmp=tempfile::tempdir().unwrap();
    let dir=Directory::open(tmp.path()).unwrap();
    let mut names=vec![".","..","first","second","..private"];
    for name in &names[2..]{fs::write(tmp.path().join(name),[]).unwrap();}
    let actual=dir.names().unwrap();
    for name in names.drain(..){
        println!("del_entry({})=={}",literal(name.as_bytes()),actual.iter().any(|entry|entry==name));
    }
    for (name,created,opened) in [("sub",0,0),("sub",1,0),("first",1,3)]{
        let result=dir.ensure(name);
        let code=match result{Ok(_)=>3,Err(exact_delivery::Error::Io(_))=>5,_=>panic!()};
        println!("del_expect_dir(created: {created},opened: {opened})=={code}");
    }
    for (name,opened,stat) in [("first",0,0),("not-here",1,0),("sub",0,1)]{
        let result=dir.open_file(name,false);
        let code=match result{Ok(Some(_))=>3,Ok(None)=>4,Err(exact_delivery::Error::Io(_))=>5,_=>panic!()};
        println!("del_expect_file(opened: {opened},stat: {stat})=={code}");
    }
    let raw=std::ffi::OsStr::from_bytes(&[255]);
    fs::write(tmp.path().join(raw),[]).unwrap();
    println!("del_entry({})=={}",literal(raw.as_bytes()),dir.names().unwrap().iter().any(|entry|entry==raw));
    for e in [std::io::ErrorKind::NotADirectory,std::io::ErrorKind::InvalidData,std::io::ErrorKind::Other]{
        println!("del_leaf(not_dir: {},invalid: {},looped: false)=={}",e==std::io::ErrorKind::NotADirectory,e==std::io::ErrorKind::InvalidData,original::is_leaf(&e.into()));
    }
}
