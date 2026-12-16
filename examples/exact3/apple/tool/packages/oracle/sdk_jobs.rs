use std::{collections::BTreeMap,path::{Path,PathBuf},os::unix::ffi::OsStrExt};
use super::{field,path,args,ffi,assert_call};
SDK_UNIQUE
fn store(k:usize)->(u8,Vec<u8>,Vec<u8>){
    let mode=(k%6) as u8;
    let mut maps:[BTreeMap<String,PathBuf>;3]=Default::default();
    let kinds=["Swift package","framework","resource bundle"];
    for i in 0..(k/6)%7{
        let p=PathBuf::from(format!("/input/Kit{i}.pkg"));
        unique(&mut maps[i%3],&p,kinds[i%3]).unwrap();
    }
    fn packed(map:&BTreeMap<String,PathBuf>)->Vec<u8>{
        let mut b=vec![];
        for p in map.values(){path(&mut b,p);}
        b
    }
    let pack=|maps:&[BTreeMap<String,PathBuf>]|{
        let mut v=vec![];
        for m in maps{field(&mut v,packed(m));}
        v
    };
    let mut s=vec![];
    let db=pack(&maps);
    if mode>=3{return (mode,db,packed(&maps[mode as usize-3]));}
    let i=mode as usize;
    let file=match (k/42)%7{
        0=>PathBuf::from(format!("/b/kIT{i}.swift")),
        1=>PathBuf::from("/b/a.b.pkg"),
        2=>PathBuf::from(std::ffi::OsStr::from_bytes(b"/b/invalid\xff.x")),
        3=>PathBuf::from(format!("/b/Kit{}.pkg",i+3)),
        _=>PathBuf::from(format!("/a/Swift{k}")),
    };
    path(&mut s,&file);
    if !maps.iter().all(BTreeMap::is_empty){s.extend(db);}
    let mut result=vec![];
    match unique(&mut maps[i],&file,kinds[i]){
        Ok(())=>{result.push(0);result.extend(pack(&maps));}
        Err(e)=>{result.push(1);result.extend(e.as_bytes());}
    }
    (mode,s,result)
}
struct Build<'a>{triple:&'a str,sdk:&'a str}
fn strings(s:&[&str])->Vec<String>{s.iter().map(|x|x.to_string()).collect()}
fn step(k:usize)->(u8,Vec<u8>,Vec<u8>){
    let mode=(k%12) as u8;
    let dir=format!("dir with space/SDK{}",k%71237);
    let root=PathBuf::from(match (k/12)%5{0=>"",1=>"/",2=>"a//",3=>"π",_=>&dir});
    let mut s=vec![];
    let mut v=vec![];
    if mode<2{
        let ctx=Build{triple:if k&2==0 {"arm64-apple-macos14"}else{"arm64-apple-ios18.0-simulator"},sdk:&dir};
        for a in [root.to_str().unwrap(),ctx.triple,ctx.sdk]{field(&mut s,a);}
        SDK_ARGS
        if mode==1{SDK_SHOW}
        super::args(&mut v,&args);
    }else if mode==5{
        let bundle=&root;
        path(&mut s,bundle);
        for i in 0..(k/12)%4{
            let source=PathBuf::from(format!("/kits/Item{i}.bundle"));
            SDK_DEST
            path(&mut s,&source);
            path(&mut v,&source);
            path(&mut v,&target);
        }
    }else if mode==6{
        let mask=k/12;
        s.extend([mask as u8&1,(mask>>1)as u8&1,(mask>>2)as u8&1]);
        let lock=Flags(s[0]!=0,s[1]!=0);
        let copied=Flags(false,s[2]!=0);
        v.push(lock_result(lock,copied));
    }else{
        let bin=root.clone();
        s.extend(root.as_os_str().as_bytes());
        match mode{
            2|3=>{
                SDK_SEARCH
                args(&mut v,&search);
            }
            4=>{SDK_ARCHIVE v.extend(archive.as_os_str().as_bytes());}
            7=>v.extend(root.join("AppSDK").as_os_str().as_bytes()),
            8=>v.extend(root.join("Sources/ExactAppSDK").as_os_str().as_bytes()),
            9=>v.extend(root.join("Package.resolved").as_os_str().as_bytes()),
            10=>v.extend(root.join("Modules").as_os_str().as_bytes()),
            _=>v.extend(b"enum ExactAppSDK {}\n"),
        }
    }
    (mode,s,v)
}
struct Flags(bool,bool);
impl Flags{fn is_symlink(&self)->bool{self.0}fn is_file(&self)->bool{self.1}}
fn lock_result(lock:Flags,copied:Flags)->u8{
    SDK_LOCK
    0
}
pub fn compare(index:usize,k:usize,stress:bool){
    let (m,s,v)=store(k);
    if stress{assert_call(index,"sdk_store",m,&s,&v,ffi::at_packages_sdk_store);}
    else{super::emit("sdk_store",m,&s,&v);}
    let (m,s,v)=step(k);
    if stress{assert_call(index,"swiftpm",m,&s,&v,ffi::at_packages_swiftpm);}
    else{super::emit("swiftpm",m,&s,&v);}
}
