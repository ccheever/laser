include!("abi/inputs.rs");
use ffi as k;
use exact_engine_api::{CapabilityInfo,Kind,Recovery};
use std::collections::BTreeMap;
#[derive(Clone,Debug,PartialEq)]
enum Notice { Start{id:u64, stamp:CapabilityInfo, stream:bool}, Cancel(u64) }
mod stock {
    use super::*;
    include!("stock_leases.rs");
    impl Projection {
        pub fn apply(&mut self,n:Notice){self.push(n)}
        pub fn take(&mut self)->Vec<Notice>{std::mem::take(&mut self.notices)}
        pub fn answer(&mut self,id:u64,finish:bool)->Option<CapabilityInfo>{
            if finish{self.live.remove(&id)}else{self.live.get(&id).cloned()}.map(|r|r.0)
        }
    }
}
mod mixed {
    use super::*;
    include!("mixed_leases.rs");
    impl Projection {
        pub fn apply(&mut self,n:Notice){self.push(n)}
        pub fn take(&mut self)->Vec<Notice>{
            assert!(k::ai_module_take(&mut self.state,self.notices.len() as u32).unwrap());
            std::mem::take(&mut self.notices)
        }
        pub fn answer(&mut self,id:u64,finish:bool)->Option<CapabilityInfo>{
            reply_stamp(self,id,finish,true)
        }
    }
}
fn main(){
    let mut a=stock::Projection::default();
    let mut b=mixed::Projection::default();
    let mut seed=177_u64;
    let mut next=||{seed^=seed<<13;seed^=seed>>7;seed^=seed<<17;seed};
    let mut calls=0;
    for _ in 0..100000 {
        let id=next()%47;
        match next()%9 {
            0=>assert_eq!(a.take(),b.take()),
            1|2|3=>{let finish=next()%2==0;assert_eq!(a.answer(id,finish),b.answer(id,finish))},
            4|5=>{a.apply(Notice::Cancel(id));b.apply(Notice::Cancel(id))},
            _=>{
                let kind=match next()%4 {0=>Kind::OneShot,1=>Kind::Subscription,
                    2=>Kind::Durable(Recovery::Idempotent),_=>Kind::Durable(Recovery::Unknown)};
                let stamp=CapabilityInfo{ticket:next(),session:next(),generation:next(),owner:next(),kind};
                let notice=Notice::Start{id,stamp,stream:next()%2!=0};
                a.apply(notice.clone());b.apply(notice);
            }
        }
        assert_eq!(a.settled(),b.settled());
        assert_eq!(a.answer(id,false),b.answer(id,false));
        calls+=1;
    }
    assert_eq!(a.take(),b.take());
    for id in 0..47 {assert_eq!(a.answer(id,true),b.answer(id,true))}
    assert!(a.settled() && b.settled());
    println!("{calls}")
}
