use std::collections::BTreeSet;
use crate::inventory::lo_inventory_step;
use serde_json::Value;

fn reference(input:&[u8], changed:bool)->Result<Value,String> {
    let listing=String::from_utf8(input.to_vec()).map_err(|e|e.to_string())?;
    @LIST@
        #[cfg(any(test,debug_assertions))]
        { cargo_checks+=1; }
        locks.push(*lock);
        let reason:Option<String>=None;
        let unchanged=!changed;
        @RESULT@
}

fn check(input:&[u8],changed:bool)->Result<Value,String>{
    let mut state=[0;40];
    let mut bytes=[0u8;2048];
    let mut r=[0;6];
    let mut action=0;
    for _ in 0..64 {
        let op=lo_inventory_step(action,4,&1u64.to_le_bytes(),&mut state,&mut bytes,&r).unwrap();
        if op==0 {
            if state[11]!=0{return Err(String::from_utf8(bytes[state[9] as usize..(state[9]+state[10]) as usize].to_vec()).unwrap());}
            return value(&state,&bytes);
        }
        action=1;
        r=[state[1],0,0,state[2],state[3],0];
        let data:&[u8]=match op {
            12 if state[4]==41=>input,
            12=>b"",
            6=>{r[1]=1; b""},
            3 if state[4]==48 && changed=>b"changed",
            3=>b"same",
            _=>panic!("{op} {input:?}"),
        };
        r[5]=data.len() as u64;
        let begin=state[9] as usize;
        bytes[begin..begin+data.len()].copy_from_slice(data);
    }
    panic!("did not finish: {input:?}")
}
fn value(state:&[u64],bytes:&[u8])->Result<Value,String>{
    @ASSEMBLE@

pub fn run(n:usize){
    let mut seed=0x9fe5e6f4u32;
    let mut total=0;
    for i in 0..n {
        seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let dir=["x","'","\n","é","a/b","\t","🧩","a\0b"][(seed>>20) as usize%8];
        let mut bytes=format!("{dir}{seed}/Cargo.lock\0Cargo.toml\0Cargo.lock\0Cargo.lock").into_bytes();
        match seed%8 {
            0=>bytes.truncate(seed as usize%bytes.len()),
            1=>bytes[0]=(i>>3) as u8,
            2=>bytes.extend_from_slice(b"\0a\xf0\x9f"),
            3=>bytes.clear(),
            4=>bytes.extend_from_slice(b"\0z/Cargo.lock\0"),
            5=>bytes.push(0),
            _=>(),
        }
        let changed=seed&64!=0;
        assert_eq!(reference(&bytes,changed),check(&bytes,changed),"input={bytes:?}");
        total+=1;
    }
    println!("listings={total}");
}
