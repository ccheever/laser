use std::{hint::black_box,time::Instant};
mod k { include!("abi/entry.rs"); }

fn measure(lines: &[u32], k: bool) -> (u128,u64) {
    let now=Instant::now();
    let mut sum=0u64;
    for _ in 0..64 {
        for &line in black_box(lines) {
            let code=if k {
                k::cl_package_line(black_box(line)).unwrap()
            } else {
                contract_lower::package_line(black_box(line))
                    .map_or(u64::MAX,|(a,b)|((a as u64)<<32)|u64::from(b))
            };
            sum=sum.rotate_left(1)^black_box(code);
            sum=sum.wrapping_add(1);
        }
    }
    (now.elapsed().as_nanos(),sum)
}
fn main() {
    let mut x=0x5ca1eu32;
    let edges=[(1u32<<28)-1,1<<28,(1<<29)-1,1<<29];
    let lines:Vec<u32>=(0..16384).map(|i|{
        x=x.wrapping_mul(1664525).wrapping_add(1013904223);
        if i%7==0 { edges[i%4] } else {x>>2}
    }).collect();
    println!("pair,rust_ns,k_ns,control_rust_ns,checksum");
    for i in 0..9 {
        let a=measure(&lines,i%2==1);
        let b=measure(&lines,i%2==0);
        let c=measure(&lines,false);
        assert!(a.1==b.1 && b.1==c.1);
        let (r,k)=if i%2==0 {(a,b)} else {(b,a)};
        println!("{i},{},{},{},{}",r.0,k.0,c.0,c.1);
    }
}
