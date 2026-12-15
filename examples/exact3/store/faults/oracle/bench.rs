include!(concat!(env!("S"),"/faults/faults.rs"));
use std::{hint::black_box,time::Instant};
fn measure(k:bool)->(u128,u64){
    let start=Instant::now();
    let mut sum=0u64;
    let mut dst=[0;104];
    for i in 0..20000{
        let n=black_box(2+i%7);
        let v=if k {
            let len=sf_masks(n as u64,&mut dst).unwrap();
            dst[..len as usize].to_vec()
        }else{exact_store_faults::masks(n as usize)};
        for &b in black_box(&v){sum=sum.wrapping_mul(31).wrapping_add(b.into());}
    }
    (start.elapsed().as_nanos(),sum)
}
fn main(){
    println!("20000 sector mask sets (2..8), Rust ns, K ns, checksum");
    for i in 0..5{
        let mut v=[(0,0);2];
        for j in 0..2{let k=(i+j)%2;v[k]=measure(k==1);}
        assert_eq!(v[0].1,v[1].1);
        println!("{},{},{}",v[0].0,v[1].0,v[0].1);
    }
}
