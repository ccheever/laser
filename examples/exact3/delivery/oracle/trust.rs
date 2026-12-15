use super::{common::*,literal};
use exact_trust::*;
include!("trust_packet.rs");
struct Capture(std::cell::RefCell<Vec<u8>>);
impl Capture {
    fn new()->Self{Self(std::cell::RefCell::new(vec![1]))}
    fn check(&self,data:Vec<u8>,expected:u32) {
        println!("del_dispatch(data: {},answers: {},expected: {expected})",literal(&data),literal(&self.0.borrow()));
    }
}
impl Ed25519Verifier for Capture {
    fn verify(&self,key:&[u8;32],msg:&[u8],sig:&[u8;64])->bool{
        let ok=RingEd25519Verifier.verify(key,msg,sig);
        let mut bytes=self.0.borrow_mut();
        bytes.push(ok as u8);
        bytes.extend(key);
        bytes.extend(sig);
        bytes.extend(msg);
        ok
    }
}
pub fn replay(){
    let f=Fixture::new();
    let state=f.bootstrap();
    let policy=VerifierPolicy::default();
    for now in [0,NOW-310,NOW,NOW+100,NOW+110] {
        let capture=Capture::new();
        let v=verify_root_self_signature(&state.root_bytes,Some(now),&capture,policy);
        let code=match v {Ok(_)=>0,Err(TrustError::FutureTimestamp{..})=>1,Err(TrustError::RootExpired{..})=>3,_=>panic!()};
        capture.check(packet(0,&state,Some(now),&[],None,&[],policy,Default::default()),[0,47,0,53][code]);
        println!("del_expect_root(s: {},now: {now},code: {code})",literal(&state.root_bytes));
    }
    for floor in [0,1,2]{
        let mut st=state.clone();
        st.targets_seq_floor=floor;
        let signed=f.signed(1,&f.manifest(&[]));
        let capture=Capture::new();
        let v=verify_update(&st,Some(NOW),&[],Some(&signed.timestamp),&signed.targets,&capture,policy);
        let code=match v.map_err(|e|e.error) {Ok(_)=>0,Err(TrustError::TargetsRollback{..})=>1,Err(TrustError::ImmutableConflict{..})=>2,_=>panic!()};
        capture.check(packet(3,&st,Some(NOW),&[],Some(&signed.timestamp),&signed.targets,policy,Default::default()),[0,58,59][code]);
        println!("del_trust_pin(timestamp: false,disjoint: false,has_pin: true,empty: true,equal: false,seq: 1,floor: {floor})=={code}");
    }
    for now in [None,Some(0),Some(699),Some(700),Some(u64::MAX)] {
        let mut st=state.clone();
        st.time_floor=1000;
        let capture=Capture::new();
        let v=verify_root_chain(&st,now,&[],&capture,policy);
        let outcome=match &v {Ok(_)=>0,Err(e)=>match e.error{
            TrustError::ClockUnavailable=>45,TrustError::ClockRollback{..}=>46,
            TrustError::FutureTimestamp{..}=>47,TrustError::RootExpired{..}=>53,_=>panic!()
        }};
        capture.check(packet(1,&st,now,&[],None,&[],policy,Default::default()),outcome);
        let code=match v.map_err(|e|e.error){Err(TrustError::ClockUnavailable)=>1,Err(TrustError::ClockRollback{..})=>2,_=>0};
        println!("del_trust_clock(present: {},now: {},floor: 1000,steps: 0)=={code}",now.is_some(),now.unwrap_or_default());
    }
}
pub fn signatures(){
    let f=Fixture::new();
    let signed=f.signed(1,&f.manifest(&[]));
    let (env,_)=parse_targets(&signed.targets).unwrap();
    let key=f.root.targets.keys[0].public_key;
    let mut sig=env.signatures[0].signature;
    for i in 0..2 {
        if i==1 {sig[63]^=128;}
        let ok=RingEd25519Verifier.verify(&key,env.payload.as_bytes(),&sig);
        println!("trust_ed25519(key: {},msg: {},sig: {})=={ok}",literal(&key),literal(env.payload.as_bytes()),literal(&sig));
    }
}
