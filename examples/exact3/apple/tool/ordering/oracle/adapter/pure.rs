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
    let bytes=output(|dst| at_ordering_message(code,a,b,x,y,dst));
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

pub fn verify_link_map_order(map:&[u8],expected_symbols:&[String])->Result<()> {
    let mut spans=Vec::with_capacity(2*expected_symbols.len());
    let mut names=Vec::new();
    for sym in expected_symbols{
        spans.extend([u32::try_from(names.len()).unwrap(),u32::try_from(sym.len()).unwrap()]);
        names.extend_from_slice(sym.as_bytes());
    }
    let mut d=[0;3];
    let status=at_verify_link_map_order(map,&names,&spans,&mut d).unwrap();
    if status==0{return Ok(())}
    if status>2{return Err(Failure::Internal("order file index unavailable".into()))}
    let i=d[0] as usize;
    Err(failure(6+status,expected_symbols[i].as_bytes(),expected_symbols[i.saturating_sub(1)].as_bytes(),d[1],d[2]))
}
