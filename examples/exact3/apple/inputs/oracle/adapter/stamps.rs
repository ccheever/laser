// The engine API wire record is the persistent stamp, including recovery.
fn encode_stamp(info:&CapabilityInfo)->crate::k::EaCapabilityInfo {
    use exact_engine_api::{Kind,Recovery};
    let (kind,recovery)=match info.kind {
        Kind::OneShot=>(0,0),
        Kind::Subscription=>(1,0),
        Kind::Durable(Recovery::Idempotent)=>(2,0),
        Kind::Durable(Recovery::Unknown)=>(2,1),
    };
    crate::k::EaCapabilityInfo{ticket:info.ticket,session:info.session,generation:info.generation,
                               owner:info.owner,kind,recovery}
}
fn reply_stamp(p:&mut Projection,id:u64,finish:bool,body:bool)->Option<CapabilityInfo> {
    use exact_engine_api::{Kind,Recovery};
    let mut dst=[crate::k::EaCapabilityInfo::default()];
    if !crate::k::ai_reply_module(&mut p.state,&mut p.live,&mut p.stamps,id,finish,body,&mut dst).unwrap(){
        return None
    }
    p.stamps.truncate(usize::try_from(p.state[0]).unwrap());
    p.live.truncate(p.stamps.len()*3);
    let s=dst[0];
    let kind=match (s.kind,s.recovery) {
        (0,0)=>Kind::OneShot,
        (1,0)=>Kind::Subscription,
        (2,0)=>Kind::Durable(Recovery::Idempotent),
        (2,1)=>Kind::Durable(Recovery::Unknown),
        _=>unreachable!(),
    };
    Some(CapabilityInfo{ticket:s.ticket,session:s.session,generation:s.generation,owner:s.owner,kind})
}
