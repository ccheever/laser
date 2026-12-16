// Project the original lookup from zero_base.rs onto a prepared group list.
#![allow(dead_code)]
use exact_gpu_device::{Handle, BindGroup};
use std::{hint::black_box, mem::size_of, time::Instant};
mod k {
    include!(concat!(env!("OUT_DIR"), "/joined-abi/joined.rs"));
}
type Entry = ((usize, u32, u32), Handle<BindGroup>);
struct Stock {
    prepare: Option<fn()>,
    groups: Vec<Entry>,
}
include!(concat!(env!("OUT_DIR"), "/stock_lookup.rs"));

fn run<const ARM: usize>() -> (u128,u64) {
    let mut stock=Stock{prepare:Some(||{}),groups:Vec::new()};
    let mut rows=Vec::new();
    for i in 1..=64 {
        let id=1048576+i;
        stock.groups.push((((i%7) as usize,i,i+3),Handle::new(id,9)));
        rows.push(k::RcZeroGroup{
            producer:i%7,first:i,end:i+3,offset:u64::from(i)*256,size:12,token:9<<32|u64::from(id)
        });
    }
    let state=k::RcZeroBase{enabled:1,live:64,scratch:7,capacity:32768};
    let mut digest=0u64;
    let start=Instant::now();
    for q in 0..131072u32 {
        let i=black_box(q*31%80+1);
        let producer=black_box(i%7);
        let end=black_box(i+3);
        let chosen=if ARM==0 {
            black_box(&stock).find(producer as usize,i,end)
                .map_or(0,|h|u64::from(h.generation)<<32|u64::from(h.index))
        } else if ARM==1 {
            k::rc_zero_lookup(black_box(&state),black_box(&rows),producer,i,end).unwrap()
        } else {
            let s=black_box(&state);
            let borrowed=black_box(&rows);
            if s.enabled==0 {0} else {
                borrowed[..s.live as usize].iter().find(
                    |g|g.producer==producer && g.first==i && g.end==end
                ).map_or(0,|g|g.token)
            }
        };
        digest=digest.wrapping_mul(1099511628211)^chosen;
    }
    (start.elapsed().as_nanos(),digest)
}
fn main(){
    eprintln!("Group bytes original {} K and equivalent {}. K state {}",
              size_of::<Entry>(),size_of::<k::RcZeroGroup>(),size_of::<k::RcZeroBase>());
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
