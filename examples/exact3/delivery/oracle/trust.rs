use super::{common::*,literal};
use exact_trust::*;
pub fn replay(){
    let f=Fixture::new();
    let state=f.bootstrap();
    let policy=VerifierPolicy::default();
    for now in [0,NOW-310,NOW,NOW+100,NOW+110] {
        let v=verify_root_self_signature(&state.root_bytes,Some(now),&RingEd25519Verifier,policy);
        let code=match v {Ok(_)=>0,Err(TrustError::FutureTimestamp{..})=>1,Err(TrustError::RootExpired{..})=>3,_=>panic!()};
        println!("del_expect_root(s: {},now: {now},code: {code})",literal(&state.root_bytes));
    }
    for floor in [0,1,2]{
        let mut st=state.clone();
        st.targets_seq_floor=floor;
        let signed=f.signed(1,&f.manifest(&[]));
        let v=verify_update(&st,Some(NOW),&[],Some(&signed.timestamp),&signed.targets,&RingEd25519Verifier,policy);
        let code=match v.map_err(|e|e.error) {Ok(_)=>0,Err(TrustError::TargetsRollback{..})=>1,Err(TrustError::ImmutableConflict{..})=>2,_=>panic!()};
        println!("del_trust_pin(timestamp: false,disjoint: false,has_pin: true,empty: true,equal: false,seq: 1,floor: {floor})=={code}");
    }
    for now in [None,Some(0),Some(699),Some(700),Some(u64::MAX)] {
        let mut st=state.clone();
        st.time_floor=1000;
        let v=verify_root_chain(&st,now,&[],&RingEd25519Verifier,policy);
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
