include!("abi/inputs.rs");
use ffi as k;
use std::collections::VecDeque;
type Ticket=u64;
#[derive(Debug,PartialEq,Clone)]
struct WorkerCapability { ticket:Ticket, module:Option<()>, app_call:Option<()> }
#[derive(Debug,PartialEq,Clone)]
struct Work<T> { capability:T, payload:u32 }
type Reply=u32;
macro_rules! cases {
    ($name:ident,$queue:ty,$path:literal)=>{
        mod $name {
            use super::*;
            #[derive(Default)]
            pub struct WorkerSession {
                pub work_queue:VecDeque<Work<WorkerCapability>>,
                pub pending_replies:VecDeque<(WorkerCapability,Reply)>,
                pub cancelled_queue:$queue,
                pub abort_cursor:[u32;1],
            }
            include!($path);
        }
    }
}
cases!(stock,VecDeque<Ticket>,"stock_route.rs");
cases!(mixed,Vec<Ticket>,"mixed_route.rs");
fn main(){
    let mut seed=177_u32;
    let mut next=||{seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);seed};
    let cap=|id:u32|WorkerCapability{ticket:u64::from(id%9),module:(id%4==0).then_some(()),
                                      app_call:(id%7==0).then_some(())};
    let mut rounds=0;
    for _ in 0..10000 {
        let mut a=stock::WorkerSession::default();
        let mut b=mixed::WorkerSession::default();
        for _ in 0..5 {
            let work=(0..next()%9).map(|_|Work{capability:cap(next()),payload:next()}).collect::<Vec<_>>();
            let cancel=(0..next()%15).map(|_|u64::from(next()%13)).collect::<Vec<_>>();
            let pending=(0..next()%6).map(|_|(cap(next()),next())).collect::<Vec<_>>();
            a.pending_replies.extend(pending.clone());
            b.pending_replies.extend(pending);
            a.receive_requests(work.clone(),cancel.clone());
            b.receive_requests(work,cancel);
            assert_eq!(a.work_queue,b.work_queue);
            assert_eq!(a.pending_replies,b.pending_replies);
            assert!(a.cancelled_queue.iter().eq(&b.cancelled_queue));
            rounds+=1;
        }
        let mut out=[0];
        while let Some(ticket)=a.cancelled_queue.pop_front(){
            assert!(k::ai_abort_next(&b.cancelled_queue,&mut b.abort_cursor,&mut out).unwrap());
            assert_eq!(out[0],ticket)
        }
        assert!(!k::ai_abort_next(&b.cancelled_queue,&mut b.abort_cursor,&mut out).unwrap());
    }
    println!("{rounds}")
}
