mod k { include!(env!("BINDINGS")); }

pub fn wire(flags: u32, src: &str) -> Result<String,String> {
    if src.len()>WINDOW { return wire_parts(flags,src,WINDOW); }
    let mut bytes = vec![0; src.len()+512];
    let mut n = k::web_number_rows(flags,src.as_bytes(),false,&mut bytes).unwrap();
    let failed = n == -4;
    if failed {
        n = k::web_number_rows(flags,src.as_bytes(),true,&mut bytes).unwrap();
    }
    bytes.truncate(usize::try_from(n).unwrap());
    let text = String::from_utf8(bytes).unwrap();
    if failed { Err(text) } else { Ok(text) }
}

pub use k::*;

pub fn write(mut f: impl FnMut(&mut [u8]) -> i64) -> Option<String> {
    let mut buf=vec![0;128];
    loop {
        let n=f(&mut buf);
        match n {
            -1=>buf.resize(grow(buf.len()),0),
            -4=>return None,
            _=>{
                buf.truncate(usize::try_from(n).unwrap());
                return Some(String::from_utf8(buf).unwrap());
            }
        }
    }
}

const WINDOW: usize=1<<20;
pub fn grow(n:usize)->usize {
    let next=n.saturating_mul(2).min(u32::MAX as usize);
    assert!(next>n,"K workspace exhausted");
    next
}

fn window(s:&str,cap:usize)->&str {
    &s[..s.floor_char_boundary(cap.min(s.len()))]
}

pub fn wire_parts(flags:u32,mut src:&str,cap:usize)->Result<String,String> {
    let mut out=Vec::with_capacity(src.len());
    let mut meta=[0;2];
    let mut dst=vec![0;cap+512];
    loop {
        let part=window(src,cap);
        let last=part.len()==src.len();
        let n=k::web_expressions_piece(false,flags,meta[1],out.is_empty(),last,part.as_bytes(),&mut meta,&mut dst).unwrap();
        if n == -4 {
            return Err(write(|d|k::web_number_rows(flags,&[],true,d).unwrap()).unwrap());
        }
        out.extend_from_slice(&dst[..usize::try_from(n).unwrap()]);
        assert!(last || meta[0]>0);
        src=&src[meta[0] as usize..];
        if last {return Ok(String::from_utf8(out).unwrap());}
    }
}

pub fn insert(script:&str,head:&str,helpers:&str,encoder:&str)->String {
    let fields=[script,head,helpers,encoder];
    if fields.iter().map(|s|s.len()).sum::<usize>()<=WINDOW {
        return write(|d|k::web_expr_script(script.as_bytes(),head.as_bytes(),helpers.as_bytes(),encoder.as_bytes(),d).unwrap()).unwrap()
    }
    insert_parts(fields,WINDOW)
}

pub fn insert_parts(mut fields:[&str;4],cap:usize)->String {
    let mut out=Vec::with_capacity(fields.iter().map(|s|s.len()).sum());
    let mut meta=[0;2];
    let mut dst=vec![0;cap];
    while meta[1]!=5 {
        let state=meta[1];
        let field=&mut fields[state as usize%fields.len()];
        let part=window(field,cap);
        let n=k::web_expressions_piece(true,0,state,state==0,part.len()==field.len(),part.as_bytes(),&mut meta,&mut dst).unwrap();
        out.extend_from_slice(&dst[..usize::try_from(n).unwrap()]);
        assert!(state!=meta[1] || meta[0]>0);
        *field=&field[meta[0] as usize..];
    }
    String::from_utf8(out).unwrap()
}

pub fn scalar_text(tag:u32,wrapped:bool,bits:u64,mut s:&str)->Option<Option<String>> {
    let mut dst=vec![0;s.len().min(WINDOW).max(64)];
    let mut out=Vec::new();
    loop {
        let part=window(s,WINDOW);
        match k::web_dataset_text(tag,wrapped,bits,part.as_bytes(),&mut dst).unwrap() {
            -5=>return None,
            -4=>return Some(None),
            n=>out.extend_from_slice(&dst[..usize::try_from(n).unwrap()]),
        }
        s=&s[part.len()..];
        if s.is_empty() {return Some(Some(String::from_utf8(out).unwrap()));}
    }
}
