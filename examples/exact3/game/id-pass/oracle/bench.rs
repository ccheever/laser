use std::{hint::black_box,time::Instant};
use exact_game_id_pass::*;
fn encode(id:u32)->u64 {
    match encode_id(id) {
        Ok(p)=>u32::from_le_bytes(p) as u64,
        Err(IdError::ZeroId)=>1<<32,
        Err(IdError::IdOverflow(n))=>2<<32|n as u64,
        _=>unreachable!()
    }
}
fn decode(p:u32)->u64 {
    match decode_id(p.to_le_bytes()) {
        Ok(v)=>v.unwrap_or(0) as u64,
        Err(IdError::CorruptBackgroundAlpha)=>3<<32,
        Err(IdError::CorruptAlpha{id,alpha})=>4<<32|id as u64|(alpha as u64)<<24,
        Err(IdError::WhiteSentinel)=>5<<32,
        _=>unreachable!()
    }
}

mod k {include!(concat!(env!("S"),"/abi/port.rs"));}
fn measure(k_impl:bool)->(u128,u64){
    let start=Instant::now();
    let mut sum=0u64;
    for i in 0u32..100000 {
        let [x,_y]=black_box([i.wrapping_mul(7919)%16777216,i.rotate_left(17)]);
        let v=if k_impl {k::idp_encode_id(x).unwrap()} else {encode(x)};
        sum=sum.wrapping_add(black_box(v));
    }
    (start.elapsed().as_nanos(),sum)
}
fn main(){
    println!("idp_encode_id_100000,rust_ns,k_ns,checksum");
    for i in 0..11 {
        let a=measure(i%2==1);
        let b=measure(i%2==0);
        assert_eq!(a.1,b.1);
        let (r,k)=if i%2==1 {(b,a)} else {(a,b)};
        println!("{i},{},{},{}",r.0,k.0,r.1);
    }
}
