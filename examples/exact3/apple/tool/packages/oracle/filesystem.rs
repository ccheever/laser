// Supply path observations to the original discovery body. A successful
// K replay must consume every recorded reply and agree on output order,
// content and the first error. No simulator or actual filesystem here.
use std::{cell::RefCell, collections::BTreeSet, os::unix::ffi::{OsStrExt,OsStringExt}};
use super::{field,ffi};
#[derive(Clone,PartialEq,Eq,PartialOrd,Ord)]
struct PathBuf(std::path::PathBuf);
type Path=PathBuf;
impl AsRef<std::path::Path> for PathBuf {fn as_ref(&self)->&std::path::Path{&self.0}}
impl std::ops::Deref for PathBuf {
    type Target=std::path::Path;
    fn deref(&self)->&Self::Target{&self.0}
}
#[derive(Default)]
struct Observations{case:usize,seed:usize,seq:u64,log:Vec<u8>}
thread_local! {static TRACE:RefCell<Observations>=Default::default();}
fn case()->usize{TRACE.with(|t|t.borrow().case)}
fn reply(list:bool,status:u64,payload:&[u8]){
    TRACE.with(|t|{
        let mut t=t.borrow_mut();
        let at=t.log.len() as u64+64;
        let seq=t.seq;
        t.seq+=1;
        for v in [1,seq,if list{12}else{4},0xffffffff,status,(status!=0) as u64,at,payload.len() as u64]{
            t.log.extend(v.to_le_bytes());
        }
        field(&mut t.log,payload);
    })
}
impl PathBuf{
    fn to_path_buf(&self)->Self{self.clone()}
    fn join(&self,p:impl AsRef<std::path::Path>)->Self{Self(self.0.join(p))}
    fn exists(&self)->bool{
        let yes=case()!=0;
        reply(false,0,&[yes as u8]);yes
    }
    fn canonicalize(&self)->Result<Self,&'static str>{
        let app=self.0.starts_with("/app")&&self.0.components().count()==2;
        let root=self.0.ends_with("modules/apple");
        let alias=self.0.ends_with("alias");
        let c=case();
        if (app&&c==1)||(root&&c==2)||(alias&&c==3) {
            reply(false,1,b"denied");return Err("denied")
        }
        let value=match (root,alias,c){
            (true,_,4)=>Self("/app".into()),
            (true,_,5)|(_,true,6)=>Self("/application".into()),
            (_,true,7|8)=>Self("/app/modules/apple".into()),
            _=>self.clone()
        };
        reply(false,0,value.0.as_os_str().as_bytes());
        Ok(value)
    }
    fn is_symlink(&self)->bool{
        let link=self.0.ends_with("alias")&&matches!(case(),7|9);
        reply(false,0,&[link as u8]);link
    }
    fn is_dir(&self)->bool{
        let dir=if self.0.ends_with("modules/apple"){case()!=10}else{["nested","Frameworks","Framework","FrameworksX","frameworks","sub","apple","launch"].iter().any(|s|self.0.ends_with(s))};
        let kind=if dir{1}else if self.is_file(){2}else{0};
        reply(false,0,&[kind]);dir
    }
    fn is_file(&self)->bool{
        !self.0.ends_with("Frameworks")&&!self.0.ends_with("pipe.swift")
    }
}
mod fs {
    use super::*;
    pub struct Entry(PathBuf);
    impl Entry{
        pub fn path(&self)->PathBuf{self.0.clone()}
        pub fn file_name(&self)->std::ffi::OsString{self.0.0.file_name().unwrap().to_owned()}
    }
    pub fn read_dir(dir:&Path)->Result<std::vec::IntoIter<Result<Entry,&'static str>>,&'static str>{
        let c=case();
        if c==11{reply(true,1,b"read");return Err("read");}
        if c==12{reply(true,2,b"entry");return Ok(vec![Err("entry")].into_iter());}
        let mut entries=vec![];
        let mut bytes=vec![];
        let mut add=|v:PathBuf|{
            field(&mut bytes,v.as_os_str().as_bytes());
            entries.push(Ok(Entry(v)));
        };
        if dir.0.ends_with("modules/apple"){
            if c==3||matches!(c,6..=9){add(dir.join("alias"));}
            if c==15 || c==16 {
                // On case-insensitive volumes a.swift and d.swift live in the
                // same skipped directory. A case-sensitive tree has both names.
                for leaf in ["Frameworks","FrameworksX","Framework","sub"] {add(dir.join(leaf));}
                if c==16 {add(dir.join("frameworks"));}
            } else if c>12{
                let k=TRACE.with(|t|t.borrow().seed);
                for leaf in ["Z.swift",".a.swift","Frameworks","pipe.swift","a.txt","nested","a+1.swift","apple","n.SWIFT","空.swift","apple.swift"].iter().take(k%12){
                    add(dir.join(leaf));
                }
                let mut name=format!("f{k}").into_bytes();
                if c==14{name.push(255);}
                name.extend(if k&1==0{b".swift"}else{b".SWIFT"});
                add(dir.join(std::ffi::OsString::from_vec(name)));
            }
        } else if c==15 || c==16 {
            if dir.0.ends_with("sub"){add(dir.join("Frameworks"));}
            else if dir.0.ends_with("sub/Frameworks"){add(dir.join("e.swift"));}
            else if dir.0.ends_with("FrameworksX"){add(dir.join("b.swift"));}
            else if dir.0.ends_with("Framework"){add(dir.join("c.swift"));}
            else if dir.0.ends_with("frameworks"){add(dir.join("d.swift"));}
            else {add(dir.join("a.swift")); if c==15 {add(dir.join("d.swift"));}}
        } else if dir.0.ends_with("nested"){
            add(dir.join("view.swift"));
            add(dir.join("Frameworks"));
        } else if dir.0.ends_with("apple"){
            add(dir.join("launch"));
            add(dir.join("launcher.swift"));
        } else{add(dir.join("visible.swift"));}
        reply(true,0,&bytes);Ok(entries.into_iter())
    }
}
DISCOVERY_BODY

pub fn compare(index:usize,k:usize,stress:bool){
    let app=PathBuf("/app".into());
    TRACE.with(|t|{
        let mut t=t.borrow_mut();
        t.case=k%32;t.seed=k/32;t.seq=0;t.log.clear();
        field(&mut t.log,b"/app");
        field(&mut t.log,b"/app/modules/apple");
    });
    let mut want=vec![];
    let expected=discover_swift_sources(&app);
    let failed=expected.is_err();
    match expected {
        Err(err)=>want.extend(err.as_bytes()),
        Ok(paths)=>for p in paths {field(&mut want,p.as_os_str().as_bytes());}
    }
    TRACE.with(|t|{
        let t=t.borrow();
        if !stress{
            let mut expected=vec![failed as u8,t.seq as u8];
            expected.extend(&want);
            super::emit("walk",0,&t.log,&expected);
            return;
        }
        let mut dst=vec![0xa1;want.len()+1];
        let mut req=[0;8];
        let n=ffi::at_discover_swift_sources(1,&t.log,&mut req,&mut dst[..want.len()]);
        if n!=Ok(want.len() as i64)||dst[..want.len()]!=want||dst[want.len()]!=0xa1||
            req[0]!=1||req[1]!=t.seq||req[2]!=0||(req[7]!=0)!=failed{
            panic!("discovery #{index} input {k} case {} {req:?} {n:?} got {} expected {} log {}",
                t.case,super::hex(&dst),super::hex(&want),super::hex(&t.log));
        }
    });
}
