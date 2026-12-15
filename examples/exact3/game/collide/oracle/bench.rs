use std::{hint::black_box,time::Instant};
use exact_game_collide::Part;
mod k {include!(concat!(env!("S"),"/abi/port.rs"));}
fn measure(k_impl:bool)->(u128,u64){
    let start=Instant::now();
    let mut sum=0u64;
    for i in -50000i32..50000 {
        let [x,y]=black_box([i,-i]);
        let v=if k_impl {k::co_part_cell(x as u32,y as u32).unwrap()} else {Part::cell([x,y]).bits()};
        sum=sum.wrapping_add(black_box(v));
    }
    (start.elapsed().as_nanos(),sum)
}
fn main(){
    println!("part_cell_100000,rust_ns,k_ns,checksum");
    for i in 0..11 {
        let a=measure(i%2==1);
        let b=measure(i%2==0);
        assert_eq!(a.1,b.1);
        let (r,k)=if i%2==1 {(b,a)} else {(a,b)};
        println!("{i},{},{},{}",r.0,k.0,r.1);
    }
}
