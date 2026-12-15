use exact_collection_door::{CollectionOp,PageCommit};
use exact_partition_writer::{SlotKind,Refused};
use exact_collection_api::Cut;
use std::{hint::black_box,time::Instant};

include!(env!("PW_ABI"));
#[link(name="pw",kind="static")]
unsafe extern "C" {}

fn main() {
    let use_k=std::env::args().nth(1).unwrap()=="k";
    let mut ops=vec![CollectionOp::Open {app_id:"a".into(),name:"n".into()},
        CollectionOp::Replace {rows:vec![]},
        CollectionOp::CommitPage(Box::new(PageCommit {load_id:None,page:1,final_page:true,
            rows:vec![],next_token:None}))];
    for limit in [0,1,255,256,257,usize::MAX] {
        ops.push(CollectionOp::Read {from:Cut::Low,limit});
    }
    let start=Instant::now();
    let mut sum=0u64;
    for _ in 0..500_000 {
        for op in &ops {
            let op=black_box(op);
            let slot=if use_k {
                let limit=match op {CollectionOp::Read{limit,..}=>*limit as u64,_=>0};
                ffi::pw_admit(op.kind() as u32,limit,false).unwrap()
            } else {
                match SlotKind::collection(op) {
                    Ok(k)=>k as u32,Err(Refused::ReadLimit(_))=>6,
                    Err(Refused::MigrationRequired)=>7,_=>unreachable!(),
                }
            };
            sum+=black_box(slot) as u64;
        }
    }
    println!("{} {sum}",start.elapsed().as_nanos());
}
