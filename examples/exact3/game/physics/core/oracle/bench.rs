use exact_game_physics_core::{Limits,StepError};
use std::{hint::black_box,time::Instant};
include!(concat!(env!("S"),"/abi/pc.rs"));
fn run(k:bool)->(u128,u64){
    let l=Limits{max_scratch_bytes:4096,..Default::default()};
    let mut hash=0u64;
    let start=Instant::now();
    for i in 0..500000u64 {
        let (used,n,stride)=black_box((i%2048,i%40,128));
        let mut total=[0];
        let status=if k {
            ffi::pc_limits_scratch_bytes(l.max_scratch_bytes,used,n,stride,&mut total).unwrap()
        } else {
            match l.scratch_bytes(used,n,stride) {
                Ok(v)=>{total[0]=v;0}
                Err(StepError::Capacity{required,..})=>{total[0]=required;2}
                _=>unreachable!(),
            }
        };
        hash=hash.wrapping_mul(31).wrapping_add(black_box(total[0]+status as u64));
    }
    (start.elapsed().as_nanos(),hash)
}
fn main(){
    println!("scratch_charge_500k round rust_ns k_ns checksum");
    for i in 0..8 {
        let (a,b)=if i%2==0 {(run(false),run(true))} else {let b=run(true);(run(false),b)};
        assert_eq!(a.1,b.1);
        println!("{i} {} {} {}",a.0,b.0,a.1);
    }
}
