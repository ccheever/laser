use super::literal;
use exact_delivery::*;
mod packet{include!("adapter/fault_packet.rs");}
#[allow(unused_imports)]
mod cases{include!(env!("FAULT_CASES"));}
fn capture(r:&FaultRecord,a:&SymbolArchive)->std::result::Result<SymbolicatedFault,SymbolicationError>{
    let out=symbolicate(r,a);
    let status=match &out{
        Err(SymbolicationError::BundleDigestMismatch{..})=>1,
        Err(SymbolicationError::BinaryDigestMismatch{..})=>2,
        _=>0,
    };
    let id=&r.identity;
    println!("del_identity(bundle: {},binary: {},want_bundle: {},want_binary: {})=={status}",
             literal(id.bundle_digest.as_bytes()),literal(id.binary_digest.as_bytes()),
             literal(a.bundle_digest.as_bytes()),literal(a.binary_digest.as_bytes()));
    if status==0{
        let mut s=packet::SiteInput::from(r,a);
        s.load((s.kind+1)%5,r,a);
        let (failed,text,frames)=match &out{
            Ok(v)=>(false,&v.summary,v.frames.iter().map(|loc| s.locations.iter().position(|l|l==loc).unwrap() as u8).collect::<Vec<_>>()),
            Err(SymbolicationError::UnknownSite(msg))=>(true,msg,vec![]),
            _=>unreachable!(),
        };
        let ids=s.ids.iter().flat_map(|x|x.to_le_bytes()).collect::<Vec<_>>();
        println!("del_expect_sites(kind: {},mod_id: {},ids: {},keys: {},code: {},number: {},reason: {},exits: {},failed: {},message: {},want: {})",
            s.kind,s.module,literal(&ids),literal(&s.keys),literal(s.code.as_bytes()),s.number,s.reason,s.exits,failed,literal(text.as_bytes()),literal(&frames));
    }
    out
}
pub fn replay(){
    cases::run_all();
    let mut a=cases::archive();
    let mut rec=FaultRecord{identity:cases::identity(&a.bundle_digest),timestamp_ms:0,
                           fault:FaultKind::RustPanic{file_id:11,line:5,column:2}};
    a.binary_digest.clear();
    let _=capture(&rec,&a);
    a=cases::archive();
    let _=capture(&rec,&a);
    a.ibex_offsets.insert("1:99".into(),a.plan_sites[&42].clone());
    for offsets in [vec![99,128,99],vec![128,888],vec![]] {
        rec.fault=FaultKind::IbexBytecode{module_id:1,bytecode_offsets:offsets,error_code:"π".into()};
        let _=capture(&rec,&a);
    }
    rec.fault=FaultKind::ContractPlanSite{site_id:43,refusal_code:"E".into()};
    assert!(matches!(capture(&rec,&a),Err(SymbolicationError::UnknownSite(_))));
    for reason in [RollbackReason::ExplicitReportUnhealthy,RollbackReason::SchemaIncompatibility] {
        rec.fault=FaultKind::OtaRollback(RollbackEvent{
            demoted_release:ReleaseId{sequence:5,manifest_sha256:[0x11;32]},
            recovered_to:ActiveRelease::Embedded,reason,abnormal_exit_count:1,
        });
        capture(&rec,&a).unwrap();
    }
    for cap in [0,1,2,3,7,10] {
        let mut q=FaultSinkQueue::new(cap);
        for count in [5,3,0,9]{
            for i in 0..count{rec.timestamp_ms=i;q.push(rec.clone());}
            let got=q.drain().into_iter().map(|r|r.timestamp_ms as u8).collect::<Vec<_>>();
            println!("del_expect_ring(cap: {cap},count: {count},want: {})",literal(&got));
        }
    }
}
