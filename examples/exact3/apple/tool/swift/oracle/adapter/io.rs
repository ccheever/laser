#![allow(dead_code,unused_imports)]
use std::{path::{Path,PathBuf},ffi::OsString,os::unix::ffi::OsStringExt};
include!("swift.rs");

pub fn publish(mut emit: impl FnMut(&mut [u8])->Result<i64,LaserError>)->(bool,Vec<u8>) {
    let mut dst=vec![0;512];
    loop {
        let n=emit(&mut dst).expect("K writer");
        if n>=0 {
            let len=n as u32 as usize;
            assert!(len<=dst.len());
            dst.truncate(len);
            return (n>>32!=0,dst);
        }
        let needed=usize::try_from(-n).unwrap();
        assert!(needed>dst.len() && needed<=u32::MAX as usize,"refused K input");
        dst.resize(needed.max(dst.len().saturating_mul(2)).min(u32::MAX as usize),0);
    }
}

pub fn bytes(emit: impl FnMut(&mut [u8])->Result<i64,LaserError>)->Vec<u8> {
    let (bad,b)=publish(emit);
    assert!(!bad);
    b
}
pub fn string(emit: impl FnMut(&mut [u8])->Result<i64,LaserError>)->String {
    String::from_utf8(bytes(emit)).unwrap()
}
pub fn frames(mut b:&[u8])->Vec<&[u8]> {
    let mut items=vec![];
    while !b.is_empty(){
        let len=u32::from_le_bytes(b[..4].try_into().unwrap()) as usize;
        items.push(&b[4..4+len]);
        b=&b[4+len..];
    }
    items
}
pub fn text(b:&[u8])->String {String::from_utf8(b.to_vec()).unwrap()}
pub fn path(b:&[u8])->PathBuf {OsString::from_vec(b.to_vec()).into()}
pub fn attach(b:&[u8],header:&mut String,sources:&mut Vec<PathBuf>){
    let mut parts=frames(b).into_iter();
    if let Some(h)=parts.next(){header.push_str(&text(h))}
    sources.extend(parts.map(path));
}
pub fn selection(dir:&Path, var:&str, ask:impl Fn(u32,bool,&[u8])->Result<u32,LaserError>)->bool {
    let mut result=ask(0,false,&[]).unwrap();
    if result==2 {
        let value=std::env::var_os(var);
        result=ask(1,value.is_some(),value.as_deref().unwrap_or_default().as_encoded_bytes()).unwrap();
    }
    if result==3 {
        let file=std::fs::read(dir.join("app.json")).ok();
        result=ask(2,file.is_some(),file.as_deref().unwrap_or_default()).unwrap();
    }
    assert!(result<2);
    result==1
}

pub fn render(flags:&[u8],mode:u32,splits:&[u32],routes:&[u8],auth:&[u8],surface:&[u8],contacts:&[u8])->String {
    let mut scratch=Vec::new();
    string(|dst|{
        scratch.resize(dst.len(),0);
        at_swift_job(flags,mode,splits,routes,auth,surface,contacts,&mut scratch,dst)
    })
}
pub fn cell(data:&mut &[u8])->u32 {
    let (head,tail)=data.split_at(4);
    *data=tail;
    u32::from_le_bytes(head.try_into().unwrap())
}
pub fn frame(data:&mut &[u8])->String {
    let n=cell(data);
    let (word,tail)=data.split_at(n as usize);
    *data=tail;
    text(word)
}
