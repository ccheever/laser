#![allow(non_snake_case,dead_code,unused_imports)]
use std::cell::RefCell;
#[derive(Default)]
struct Encoder(RefCell<Vec<u8>>);
impl Encoder {
    fn setComputePipelineState(&self,_:&()) { self.0.borrow_mut().extend([1,0]); }
}
mod ffi {
    use super::*;
    pub fn compute_set_buffer(enc:&Encoder,slot:u8,token:u8,_:usize){
        enc.0.borrow_mut().extend([token,slot]);
    }
    pub fn compute_set_bytes(enc:&Encoder,slot:u8,_:&ClampParams){
        enc.0.borrow_mut().extend([4,slot]);
    }
    pub fn dispatch(enc:&Encoder,grid:[u8;3],threads:[u8;3]){
        assert_eq!(grid,[1;3]);
        assert_eq!(threads,[1;3]);
        enc.0.borrow_mut().extend([5,grid[0]]);
    }
}
struct ClampParams { dst_index:u32,max_indices:u32 }
fn main(){
    if std::env::args().len()>1 { println!("{{}}"); return; }
    let enc=Encoder::default();
    let (pipeline,dst,base_offset)=((),2,0);
    // SETUP
    println!("gm_test_commands(draw: false,expected: b\"{}\")",literal(&enc.0.take()));
    let (src,o,k,max_indices)=(3,&0usize,0,0);
    // DRAW
    println!("gm_test_commands(draw: true,expected: b\"{}\")",literal(&enc.0.take()));
    for (overflow,message) in [(true,/* SIZE */),(false,/* ENCODER */)] {
        println!("gm_test_failure(overflow: {overflow},expected: b\"{message}\")");
    }
}
fn literal(bytes:&[u8])->String { bytes.iter().map(|b|format!("\\x{b:02x}")).collect() }
