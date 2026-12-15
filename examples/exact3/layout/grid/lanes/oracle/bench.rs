fn timed(ported:bool)->(u128,u64) {
    use std::{hint::black_box,time::Instant};
    let positions: [i64;32] = core::array::from_fn(|i|((i*5197)%127) as i64);
    let mut hash=0u64;
    let start=Instant::now();
    for i in 0..262144 {
        let n=black_box([2,4,16,32][(i/256)%4]);
        let explicit=black_box((i%11==0).then_some(i%7));
        let width=black_box(1+i%n.min(4));
        let cursor=black_box(i%33);
        let mask=black_box(0xf7ff_ffffu64.rotate_right((i%32) as u32));
        let occupied=|t:usize| (mask>>t)&1!=0;
        let input=black_box(&positions[..n]);
        let (lane,y)=if ported {
            candidate::pick_lane(input,occupied,cursor,explicit,width,7,12,i%5==0)
        }else{
            pick_lane(input,occupied,cursor,explicit,width,7,12,i%5==0)
        };
        hash=hash.wrapping_mul(37).wrapping_add(lane as u64+(y as u64)*32);
    }
    (start.elapsed().as_nanos(),hash)
}
pub(crate) fn benchmark() {
    if let Some(arm)=std::env::args().nth(2) {
        println!("{}",timed(arm=="k").1);
        return;
    }
    assert_eq!(timed(true).1,timed(false).1);
    println!("pair,first,iterations,rust_ns,k_ns,rust_control_ns,checksum");
    for i in 1..=15 {
        let k=i%2==0;
        let a=timed(k);
        let b=timed(!k);
        let control=timed(false);
        assert_eq!(a.1,b.1);
        assert_eq!(a.1,control.1);
        let (r,t,first)=if k {(b,a,"k")} else {(a,b,"rust")};
        println!("{i},{first},262144,{},{},{},{}",r.0,t.0,control.0,t.1);
    }
}
