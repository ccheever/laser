use exact_game_steer::Limits;
use std::{hint::black_box,time::Instant};
mod k {include!(concat!(env!("S"),"/abi/port.rs"));}
fn measure(native:bool)->(u128,u64){
    let start=Instant::now();
    let mut total=0u64;
    for hz in 1..100001 {
        let n=black_box(hz);
        let dt=if native {assert_eq!(k::st_limits_new(1f32.to_bits(),1f32.to_bits(),n).unwrap(),0);k::st_limits_dt(n).unwrap()} else {Limits::new(1.,1.,n).dt().to_bits()};
        total+=u64::from(black_box(dt));
    }
    (start.elapsed().as_nanos(),total)
}
fn main(){
    println!("dt_100000,rust_ns,k_ns,checksum");
    for i in 0..11 {
        let a=measure(i%2==1);
        let b=measure(i%2==0);
        assert_eq!(a.1,b.1);
        let (r,k)=if i%2==1 {(b,a)} else {(a,b)};
        println!("{i},{},{},{}",r.0,k.0,r.1);
    }
}
