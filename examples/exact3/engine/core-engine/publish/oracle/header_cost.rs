// Isolate construction, comparison and difference after slot resolution.
extern crate alloc;
use std::{alloc::{GlobalAlloc,Layout,System},cell::Cell,hint::black_box,time::Instant};
use publish_k as k;
include!("header_inputs.rs");
use exact_core::SlotId;
type Set=std::collections::BTreeSet<SlotId>;
type Update=Option<(Set,Vec<SlotId>,Vec<SlotId>)>;
struct View {covered_headers:Set}
struct Host {view:View}
type Compute=fn(&Host,&[Option<SlotId>])->Update;

fn sample(f:Compute,host:&Host,resolved:&[Option<SlotId>],n:usize)->u128 {
    let at=Instant::now();
    for _ in 0..n {
        drop(black_box(f(black_box(host),black_box(resolved))));
    }
    at.elapsed().as_nanos()
}

fn main(){
    for n in [16,256,2048] {
        for order in ["sorted","reverse","mixed"] {
            let slots=(0..n).map(|slot|SlotId{slot,generation:1}).collect();
            let host=Host{view:View{covered_headers:slots}};
            let mut input:Vec<_>=(0..n).map(|slot|Some(SlotId{slot,generation:1+u32::from(slot%8==0)})).collect();
            if order=="reverse" {input.reverse();}
            if order=="mixed" {
                // Every size is a power of two. The odd stride is a permutation.
                input=(0..n as usize).map(|i|input[(61*i)%n as usize]).collect();
            }
            let expected=host.stock(&input);
            assert_eq!(host.bridge(&input),expected);
            assert_eq!(expected.as_ref().unwrap().1.len(),n as usize/8);
            let count=16384/n as usize;
            for f in [Host::stock as Compute,Host::bridge] {
                TOTAL.with(|x|x.set(Some((0,0))));
                let update=f(&host,&input);
                let (requests,bytes)=TOTAL.with(|x|x.take().unwrap());
                assert_eq!(update,expected);
                println!("{n} {order} memory {requests} {bytes}");
            }
            for i in 0..16 {
                let mut elapsed=[0;3];
                for j in if i%2==0 {[0,1,2]} else {[1,0,2]} {
                    let f=if j==1 {Host::bridge as Compute} else {Host::stock};
                    elapsed[j]=sample(f,&host,&input,count);
                }
                println!("{n} {order} {count} {} {} {}",elapsed[0],elapsed[1],elapsed[2]);
            }
        }
    }
}
