use crate::{Failure, Result};
use std::path::{Path,PathBuf};
use std::fs;
include!(concat!(env!("ORDER_LIB"),"/abi/ordering.rs"));

fn output(mut emit:impl FnMut(&mut [u8])->std::result::Result<i64,LaserError>)->Vec<u8>{
    let mut bytes=vec![0;256];
    let mut n=emit(&mut bytes).unwrap();
    if n<0{
        bytes.resize((-n) as usize,0);
        n=emit(&mut bytes).unwrap();
    }
    assert!(n>0 && n as usize<=bytes.len());
    bytes.truncate(n as usize);
    bytes
}
fn failure(code:u32,a:&[u8],b:&[u8],x:u64,y:u64)->Failure{
    // A single label can also exceed the ABI. Debug-quoted malformed
    // lines never contain a literal NUL. All other label suffixes are fixed.
    let bytes=if a.len()>u32::MAX as usize/2 {
        let template=output(|dst| at_ordering_message(code,&[0],b,x,y,dst));
        let mut result=Vec::new();
        for c in template {
            if c==0{result.extend_from_slice(a)}else{result.push(c)}
        }
        result
    }else{output(|dst| at_ordering_message(code,a,b,x,y,dst))};
    Failure::Internal(String::from_utf8(bytes).unwrap())
}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct ValidatedOrderFile {
    bytes:Vec<u8>,
    symbols:Vec<String>,
}
impl ValidatedOrderFile {
    pub fn parse_bytes(bytes:Vec<u8>,label:&str)->Result<Self>{
        let size=at_ordering_size(bytes.len() as u64).unwrap();
        let mut pairs=vec![0;if size==0{bytes.len()+1}else{0}];
        let n=if size==0 { at_validated_order_file_parse_bytes(&bytes,&mut pairs).unwrap() }else{ size };
        if n<0 {
            let malformed=if n == -5 { &bytes[pairs[0] as usize..][..pairs[1] as usize] }else{ &[] };
            return Err(failure((-n) as u32,label.as_bytes(),malformed,0,0));
        }
        let symbols=pairs[..2*n as usize].chunks_exact(2).map(|p|
            String::from_utf8(bytes[p[0] as usize..][..p[1] as usize].to_vec()).unwrap()
        ).collect();
        Ok(Self{bytes,symbols})
    }
    pub fn bytes(&self)->&[u8]{&self.bytes}
    pub fn symbols(&self)->&[String]{&self.symbols}
}

fn verdict(status:u32,names:&[String],d:[u64;3],wide:bool)->Result<()> {
    if status==0{return Ok(())}
    if status>2{return Err(failure(20,&[],&[],0,0))}
    let i=d[0] as usize;
    let a=names[i].as_bytes();
    let b=names[i.saturating_sub(1)].as_bytes();
    if !wide{return Err(failure(6+status,a,b,d[1],d[2]))}
    // K selects and formats the message. Substitute opaque string loans
    // once, so neither very long names nor embedded control bytes matter.
    let template=output(|dst|at_ordering_message(6+status,&[0],&[1],d[1],d[2],dst));
    let mut bytes=Vec::new();
    for c in template {
        match c{0=>bytes.extend_from_slice(a),1=>bytes.extend_from_slice(b),_=>bytes.push(c)}
    }
    Err(Failure::Internal(String::from_utf8(bytes).unwrap()))
}
pub(crate) fn windowed(map:&[u8],names:&[String],page:usize)->Result<()> {
    let mut state=[0u64;7];
    loop {
        let i=state[6] as usize;
        let data=&map[state[0] as usize..];
        let name=&names.get(i).map_or(&[][..],|s|s.as_bytes())[state[1] as usize..];
        let prior=names.get(i.wrapping_sub(1)).map_or(&[][..],|s|s.as_bytes());
        let status=at_ordering_window(&data[..page.min(data.len())],&name[..page.min(name.len())],
            &prior[..page.min(prior.len())],data.len()<=page,name.len()<=page,prior.len()<=page,
            names.len() as u64,&mut state).unwrap();
        if status!=3{return verdict(status,names,[state[6],state[3],state[2]],true)}
    }
}
pub fn verify_link_map_order(map:&[u8],names:&[String])->Result<()> {
    project(map,names,u32::MAX as usize)
}
pub(crate) fn project(map:&[u8],expected_symbols:&[String],limit:usize)->Result<()> {
    let bytes=expected_symbols.iter().fold(0usize,|n,s|n.saturating_add(s.len()));
    if map.len()>limit || expected_symbols.len()>limit/2 || bytes>limit {
        return windowed(map,expected_symbols,1<<20)
    }
    let mut spans=Vec::with_capacity(2*expected_symbols.len());
    let mut names=Vec::with_capacity(bytes);
    for sym in expected_symbols{
        spans.extend([names.len() as u32,sym.len() as u32]);
        names.extend_from_slice(sym.as_bytes());
    }
    let mut d=[0;3];
    let status=at_verify_link_map_order(map,&names,&spans,&mut d).unwrap();
    verdict(status,expected_symbols,d,false)
}
