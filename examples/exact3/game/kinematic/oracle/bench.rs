use std::{hint::black_box,time::Instant};
use exact_game_core::Entity;
use exact_game_physics_kinematic::Pair;
fn entity(x:u64)->Entity {Entity{index:(x>>32) as u32,generation:x as u32}}
fn low(a:u64,b:u64)->u64 {
    let e=Pair::of(entity(a),entity(b)).low;
    (e.index as u64)<<32|e.generation as u64
}

mod k {include!(concat!(env!("S"),"/abi/port.rs"));}
fn measure(k_impl:bool)->(u128,u64){
    let start=Instant::now();
    let mut sum=0u64;
    for i in 0u32..100000 {
        let [x,_y]=black_box([i.wrapping_mul(7919)%16777216,i.rotate_left(17)]);
        let v=if k_impl {k::kin_pair_of(x as u64,_y as u64).unwrap()} else {low(x as u64,_y as u64)};
        sum=sum.wrapping_add(black_box(v));
    }
    (start.elapsed().as_nanos(),sum)
}
fn main(){
    println!("kin_pair_of_100000,rust_ns,k_ns,checksum");
    for i in 0..11 {
        let a=measure(i%2==1);
        let b=measure(i%2==0);
        assert_eq!(a.1,b.1);
        let (r,k)=if i%2==1 {(b,a)} else {(a,b)};
        println!("{i},{},{},{}",r.0,k.0,r.1);
    }
}
