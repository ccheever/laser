// Retire one of three sizes or a whole view. The pinned callee
// partitions into two vectors. Both compacting versions reuse the row.
#![allow(dead_code,unused_imports)]
use std::{hint::black_box,mem::size_of,time::Instant};
mod k {include!(concat!(env!("OUT_DIR"),"/joined-abi/joined.rs"));}
include!(concat!(env!("OUT_DIR"),"/release_reference.rs"));

fn run<const ARM:usize>()->(u128,u64) {
    let mut digest=0u64;
    let start=Instant::now();
    for i in 0u32..16384 {
        let size=black_box(i%4);
        let at=(size!=3).then_some([size,45]);
        let mut w=Vec::new();
        let mut append=|value:u32|digest=digest.wrapping_mul(1099511628211)^u64::from(value);
        let depth=Format::Depth32Float as u32;
        let format=|i:u32|if i%2==1{Format::Depth32Float}else{Format::Rgba8Unorm};
        if ARM==0 {
            let rows=(0..6).map(|j|([j%3,45],format(j),Handle::new(j,1))).collect();
            let mut msaa=Msaa{acquired:Table(Some(black_box(rows)))};
            release(&mut msaa,&mut w,9,at,[false,false]);
            append(w.len() as u32);
            for t in &w {append(*t)}
            for e in msaa.acquired.0.unwrap_or_default(){append(e.2.index)}
        } else {
            let mut rows=black_box((0..6).map(|j|k::RcAcquisition{
                width:j%3,height:45,format:format(j) as u32,texture:(1u64<<32)|u64::from(j)
            }).collect::<Vec<_>>());
            let mut used=0;
            for j in 0..rows.len(){
                let r=rows[j];
                let drop=if ARM==1 {
                    let (x,y)=(size,45);
                    let found=k::rc_msaa_release(at.is_none(),x,y,r.width,r.height).unwrap();
                    let a=k::rc_msaa_action(true,false,false,r.format==depth,found,true,true).unwrap();
                    let result=k::rc_msaa_compact(&mut rows,j as u32,used,a).unwrap();
                    used=(result>>1) as u32;
                    result&1!=0
                }else if at.is_none_or(|v|v==[r.width,r.height]){
                    true
                }else{
                    rows[used as usize]=r;
                    used+=1;
                    false
                };
                if drop {
                    assert_eq!([r.width,r.height],[(r.texture as u32)%3,45]);
                    w.push(r.texture as u32);
                }
            }
            rows.truncate(used as usize);
            append(w.len() as u32);
            for t in &w{append(*t)}
            for e in rows{append(e.texture as u32)}
        }
    }
    (start.elapsed().as_nanos(),digest)
}
fn main(){
    eprintln!("K and equivalent acquisition {} Rust {}. Held row Vec {}. K target {}",
        size_of::<k::RcAcquisition>(),size_of::<Acquired>(),size_of::<Vec<Acquired>>(),size_of::<k::RcSampleTarget>());
    let mut expected = None;
    println!("round,first,stock_ns,k_ns,equivalent_ns,digest");
    for i in 0..24 {
        let mut times = [0; 3];
        for off in 0..3 {
            let j = (i + off) % 3;
            let (t, d) = match j {
                0 => run::<0>(),
                1 => run::<1>(),
                _ => run::<2>(),
            };
            assert_eq!(d, *expected.get_or_insert(d));
            times[j] = t;
        }
        if i >= 3 {
            println!(
                "{},{},{},{},{},{}",
                i - 3,
                i % 3,
                times[0],
                times[1],
                times[2],
                expected.unwrap()
            );
        }
    }
}
