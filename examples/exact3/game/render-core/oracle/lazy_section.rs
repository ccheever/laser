// The hot path asks for a pipeline a previous draw already made,
// beside 64 unmaterialized entries. A new row begins each block.
#![allow(dead_code,unused_imports)]
use std::{hint::black_box,mem::size_of,time::Instant};
mod k {include!(concat!(env!("OUT_DIR"),"/joined-abi/joined.rs"));}
include!(concat!(env!("OUT_DIR"),"/lazy_reference.rs"));

fn run<const ARM:usize>()->(u128,u64){
    let slot=Slot{registered:Registered{pipelines:(0..65).map(|_|Pipeline{lazy:true}).collect()}};
    let mut gpu=Gpu{lazy:vec![vec![None;65]],lazy_left:0,lazy_visits:0,scan:false};
    let mut table=k::RcLazyTable::default();
    let mut row=vec![k::RcLazy::default();65];
    let mut w=Vec::with_capacity(3);
    let mut digest=0u64;
    let start=Instant::now();
    for phase in 0..512u64{
        w.clear();
        if ARM==0{
            gpu.lazy[0].fill(Some((phase+1,7,false)));
            gpu.lazy_left=65;
        }else{
            table.waiting=65;
            row.fill(k::RcLazy{layout:phase+1,shader:7,tag:1});
        }
        for _ in 0..256 {
            let p=black_box(32u32);
            if ARM==0{
                gpu.ensure_pipeline(&mut w,0,p,&slot);
            }else{
                let lazy=slot.registered.pipelines[p as usize].lazy;
                if ARM==1{
                    if !k::rc_pipeline_lazy(lazy,false,table.waiting).unwrap(){continue}
                }else if !lazy||table.waiting==0{continue}
                let pending=if ARM==1 {
                    k::rc_lazy_take(&mut table,&mut row,true,p,false,false).unwrap()
                }else{
                    let taken=std::mem::take(&mut row[p as usize]);
                    if taken.tag!=0{table.waiting-=1}
                    taken
                };
                if pending.tag!=0{
                    gpu.write_pipeline(&mut w,0,p as usize,&slot,(pending.layout,pending.shader,pending.tag==2));
                }
            }
            black_box(&w);
        }
        assert_eq!(w.len(),3);
        assert_eq!(if ARM==0{gpu.lazy_left as u64}else{table.waiting},64);
        digest=w.iter().fold(digest,|h,v|h.wrapping_mul(1099511628211)^u64::from(*v));
    }
    (start.elapsed().as_nanos(),digest)
}
fn main(){
    eprintln!("Pending Rust {} K and equivalent {}. K count and visits {}",
        size_of::<Option<PendingPipeline>>(),size_of::<k::RcLazy>(),size_of::<k::RcLazyTable>());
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
