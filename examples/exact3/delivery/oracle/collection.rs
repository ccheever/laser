include!(env!("DIGEST_NAME"));
use super::common::*;
use super::literal;

pub fn replay(){
    for values in [&[1u8,2,3][..], &[3,1,2], &[0,2,1,4,3], &[4,3,1,1,2,4,5,0]] {
        let packed:Vec<[u8;32]>=values.iter().map(|&v| {let mut d=[0;32]; d[31]=v; d}).collect();
        let sorted:std::collections::BTreeSet<_>=packed.iter().copied().collect();
        let expected:Vec<_>=sorted.into_iter().flatten().collect();
        println!("del_expect_heap(input: {},ordered: {})",literal(&packed.concat()),literal(&expected));
    }
    // Retain a second manifest on the same page. Include an empty
    // batch, a lower singleton, a duplicate, a higher key and two keys.
    for batch in [&[][..], &[3u8], &[5], &[7], &[7,3]] {
        let first = [5u8;32];
        let second: Vec<_> = batch.iter().map(|&v| [v;32]).collect();
        let mut kept = std::collections::BTreeSet::from([first]);
        kept.extend(second.iter().copied());
        let ordered: Vec<_> = kept.iter().flatten().copied().collect();
        for key in [first, [3;32], [4;32]] {
            let name = exact_delivery::encode_hex(key);
            println!("del_expect_second(first: {},second: {},ordered: {},name: {},missing: {})",
                literal(&first),literal(&second.concat()),literal(&ordered),
                literal(name.as_bytes()),!kept.contains(&key));
        }
    }
    for last in ['0','9',':','A','a','f','g','/','`'] {
        let s=format!("{}{}", "0123456789abcdef".repeat(4).get(..63).unwrap(), last);
        println!("del_digest_name({})=={}",literal(s.as_bytes()),digest_name(&s));
    }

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
    // APFS requires well-formed UTF-8. Exercise the same original Rust
    // filter in memory there, and require a real directory round-trip on Linux.
    let allowed=original::accepts(std::ffi::CStr::from_bytes_with_nul(&[255,0]).unwrap());
    if !cfg!(target_os="macos") {
        fs::write(tmp.path().join(raw),[]).unwrap();
        assert_eq!(allowed,dir.names().unwrap().iter().any(|entry|entry==raw));
    }
    println!("del_entry({})=={}",literal(raw.as_bytes()),allowed);
    for e in [std::io::ErrorKind::NotADirectory,std::io::ErrorKind::InvalidData,std::io::ErrorKind::Other]{
        println!("del_leaf(not_dir: {},invalid: {},looped: false)=={}",e==std::io::ErrorKind::NotADirectory,e==std::io::ErrorKind::InvalidData,original::is_leaf(&e.into()));
    }
    for name in ["sub","absent","first"] {
        let (status,result)=match dir.child(name) {
            Ok(Some(_))=>(0,10),Ok(None)=>(1,11),
            Err(exact_delivery::Error::Io(e)) if e.kind()==std::io::ErrorKind::NotADirectory=>(3,12),
            _=>panic!()
        };
        println!("del_dir_request(kind: 2,done: 2,status: {status},unix: true)=={result}");
    }
    for (name,kind,status,ok) in [
        ("other",3,0,dir.create("other").is_ok()),("other",3,3,dir.create("other").is_ok()),
        ("file",5,0,dir.create_file("file").is_ok()),("file",5,3,dir.create_file("file").is_ok()),
        ("file",6,0,dir.rename("file",&dir,"renamed").is_ok()),
        ("file",6,1,dir.rename("file",&dir,"renamed").is_ok()),
        ("renamed",7,0,dir.unlink_file("renamed".as_ref()).is_ok()),
        ("renamed",7,1,dir.unlink_file("renamed".as_ref()).is_ok()),
        ("",8,0,dir.sync().is_ok()),
        ("other",9,0,dir.remove_empty("other".as_ref()).is_ok()),
        ("other",9,1,dir.remove_empty("other".as_ref()).is_ok()),
    ]{
        assert_eq!(ok,status==0,"{name}");
        println!("del_dir_request(kind: {kind},done: {kind},status: {status},unix: true)=={}",if ok {10} else {12});
    }
    let invalid=original::invalid("diagnostic");
    let code=match invalid{exact_delivery::Error::Io(e) if e.kind()==std::io::ErrorKind::InvalidData=>2,_=>panic!()};
    println!("del_invalid()=={code}");
}
