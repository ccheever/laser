// Measure the hint walk separately from descriptor and shader encoding.
// Each arm records identical pipeline ids and layout tokens in order.
#![allow(dead_code,unused_imports)]
use std::{hint::black_box,mem::size_of,time::Instant};
mod k {include!(concat!(env!("OUT_DIR"),"/joined-abi/joined.rs"));}
type Pending=(u64,u64,bool);
struct Pipeline {vertex:&'static str}
struct Registered {name:&'static str,pipelines:Vec<Pipeline>}
struct Slot {registered:Registered}
struct Gpu {lazy:Vec<Vec<Option<Pending>>>}
struct Renderer {gpu:Gpu,slots:Vec<Slot>}
#[derive(Default)]
struct Writer {commands:Vec<(usize,u64)>,bytes:Vec<u8>}
type Frame=Writer;
impl Gpu {
    fn write_pipeline(&self,w:&mut Writer,_:usize,p:usize,_:&Slot,pending:Pending){
        w.commands.push((p,pending.0))
    }
}
include!(concat!(env!("OUT_DIR"),"/hint_body.rs"));

fn run<const ARM:usize>()->(u128,u64){
    let slots=(0..4).map(|i|Slot{registered:Registered{
        name:["blocks","clouds","lights","sheets"][i],
        pipelines:(0..65).map(|p| Pipeline{vertex:if p%3==1{"main"}else{"skin"}}).collect()
    }}).collect();
    let pending:Vec<_>=(0..65).map(|n|(n!=32).then_some((n+1,5,false))).collect();
    let rows:Vec<_>=pending.iter().map(|v|v.map_or_else(k::RcLazy::default,
        |(layout,shader,_)|k::RcLazy{layout,shader,tag:1})).collect();
    let tagged=vec![rows;4];
    let r=Renderer{slots,gpu:Gpu{lazy:vec![pending;4]}};
    let mut digest=0u64;
    let start=Instant::now();
    for n in 0..4096{
        let producer=black_box(["blocks","absent","sheets","clouds"][n%4]);
        let first=black_box(["main","skin"][(n/4)%2]);
        let result=if ARM==0 {
            r.pipeline_hints(producer,first)
        }else{
            let mut w=Writer::default();
            for (slot,row) in r.slots.iter().zip(&tagged) {
                let owner=slot.registered.name;
                let mut passes=if ARM==1{
                    k::rc_hint_order(owner.as_bytes(),producer.as_bytes(),row.len().try_into().unwrap()).unwrap()
                }else if !row.is_empty()&&owner==producer{0x21}else{0};
                while passes!=0{
                    let priority=match passes&15{1=>true,2=>false,_=>unreachable!()};
                    passes>>=4;
                    for (p,cell) in row.iter().enumerate(){
                        let entry=slot.registered.pipelines[p].vertex;
                        let keep=if ARM==1{
                            k::rc_lazy_hint(cell,first.as_bytes(),entry.as_bytes(),priority).unwrap()
                        }else{cell.tag!=0&&(first==entry)==priority};
                        if keep{w.commands.push((p,cell.layout))}
                    }
                }
            }
            w
        };
        assert_eq!(result.commands.len(),if n%4==1{0}else{64});
        for (p,layout) in black_box(result.commands){
            digest=digest.wrapping_mul(1099511628211)^(p as u64)<<32^layout;
        }
    }
    (start.elapsed().as_nanos(),digest)
}
fn main(){
    eprintln!("Hint pending cells stock {} K and equivalent {} output cell {}",
        size_of::<Option<Pending>>(),size_of::<k::RcLazy>(),size_of::<(usize,u64)>());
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
