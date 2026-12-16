// Alternate equivalent replacements so the live owner, like the Rust set,
// starts each timed operation with the opposite generation installed.
extern crate alloc;
use std::{alloc::{GlobalAlloc,Layout,System},cell::Cell,hint::black_box,time::Instant};
include!("header_inputs.rs");
use exact_core::SlotId;
type Set=std::collections::BTreeSet<SlotId>;
type Update=Option<(Vec<SlotId>,Vec<SlotId>)>;
#[derive(Default)]
struct View<S> {covered_headers:S}
#[derive(Default)]
struct Host<S> {view:View<S>}

fn sample<S>(host:&mut Host<S>, f:fn(&mut Host<S>,&[Option<SlotId>])->Update,
             inputs:&[Vec<Option<SlotId>>;2], n:usize)->u128 {
    let at=Instant::now();
    for j in 0..n {
        drop(black_box(f(black_box(host),black_box(&inputs[j%2]))));
    }
    at.elapsed().as_nanos()
}

fn metered<T>(action:impl FnOnce()->T)->(T,[usize;2]) {
    TOTAL.with(|x|x.set(Some((0,0))));
    let answer=action();
    let (requests,bytes)=TOTAL.with(|x|x.take().unwrap());
    (answer,[requests,bytes])
}

fn main(){
    for n in [16,256,2048] {
        for order in ["sorted","reverse","mixed"] {
            let inputs=[2,1].map(|generation| {
                let mut rows:Vec<_>=(0..n).map(|slot|Some(SlotId{slot,
                    generation:if slot%8==0 {generation} else {1}})).collect();
                if order=="reverse" {rows.reverse();}
                if order=="mixed" {
                    rows=(0..n as usize).map(|i|rows[(61*i)%n as usize]).collect();
                }
                rows
            });
            let ((mut stock,expected),a)=metered(||{
                let mut h=Host::<Set>::default();
                let result=h.stock(&inputs[1]);
                (h,result)
            });
            let ((mut bridge,actual),b)=metered(||{
                let mut h=Host::<state::HeaderStore>::default();
                let result=h.bridge(&inputs[1]);
                (h,result)
            });
            assert_eq!(expected,actual);
            let mut control=Host::<Set>::default();
            assert_eq!(control.stock(&inputs[1]),expected);
            let (expected,c)=metered(||stock.stock(&inputs[0]));
            let (actual,d)=metered(||bridge.bridge(&inputs[0]));
            assert_eq!(expected,actual);
            assert_eq!(expected.as_ref().unwrap().0.len(),n as usize/8);
            assert_eq!(control.stock(&inputs[0]),expected);
            for (phase,[requests,bytes]) in [("initial",a),("initial",b),("memory",c),("memory",d)] {
                println!("{n} {order} {phase} {requests} {bytes}");
            }
            assert_eq!(stock.stock(&inputs[1]),bridge.bridge(&inputs[1]));
            assert_eq!(control.stock(&inputs[1]).unwrap().1.len(),n as usize/8);
            let count=16384/n as usize;
            for i in 0..16 {
                let mut elapsed=[0;3];
                for j in if i%2==0 {[0,1,2]} else {[1,0,2]} {
                    elapsed[j]=match j {
                        0=>sample(&mut stock,Host::stock,&inputs,count),
                        1=>sample(&mut bridge,Host::bridge,&inputs,count),
                        _=>sample(&mut control,Host::stock,&inputs,count),
                    };
                }
                println!("{n} {order} {count} {} {} {}",elapsed[0],elapsed[1],elapsed[2]);
            }
        }
    }
}
