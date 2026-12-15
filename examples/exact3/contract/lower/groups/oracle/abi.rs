#[path="abi/groups.rs"]
#[allow(dead_code)]
mod cl_ffi;
use std::collections::BTreeSet;
fn bytes(s:&str)->Vec<u8>{
    if s=="-"{return vec![]}
    s.as_bytes().chunks_exact(2).map(|p|u8::from_str_radix(std::str::from_utf8(p).unwrap(),16).unwrap()).collect()
}
fn main(){
    let mut n=0;
    let mut faults=0;
    let mut ops=BTreeSet::new();
    let mut detected=BTreeSet::new();
    let mut dst=vec![0;4096];
    for line in std::fs::read_to_string(std::env::args().nth(1).unwrap()).unwrap().lines(){
        let mut fields=line.split(' ');
        let op:u32=fields.next().unwrap().parse().unwrap();
        let x=bytes(fields.next().unwrap());
        let answer:u32=fields.next().unwrap().parse().unwrap();
        let expected=bytes(fields.next().unwrap());
        dst.fill(0xaa);
        let actual=cl_ffi::cl_groups_query(op,&x,&mut dst).unwrap();
        if answer!=actual || dst[..expected.len()]!=expected{
            if faults<10{println!("op {op} case {n} expected {answer} {expected:?} got {actual} {:?} input {:?}",&dst[..(actual as usize).min(130)],String::from_utf8_lossy(&x))}
            faults+=1;
        }
        ops.insert(op);
        if answer!=u32::MAX || !expected.is_empty(){detected.insert(op);}
        n+=1;
    }
    println!("{n} vectors, {} operations, {faults} mismatches, absent result bypass not detected {:?}",ops.len(),ops.difference(&detected).collect::<Vec<_>>());
    assert_eq!(faults,0);assert_eq!(ops,detected);
}
