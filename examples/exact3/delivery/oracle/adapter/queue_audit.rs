// Feed identical owned records through the stock queues and the mixed
// adapter. Compare every field after eviction, clone, drain and reuse.
use super::{Seed,stock};
use stock::{ReleaseIdentity,FaultRecord,FaultKind,RollbackEvent,TelemetrySample};

mod mixed {
    use super::*;
    include!(env!("QUEUE_ADAPTER"));
}

pub(super) fn exercise(trials:usize)->[usize;2] {
    use FaultKind::*;
    let mut random=Seed(0x86b45b18cdb679ff);
    let mut n=0;
    while n<trials {
        let capacity=match n {
            0=>4098, _=>[0,1,2,3,7,32,usize::MAX][random.next()%7],
        };
        let mut a=stock::FaultSinkQueue::new(capacity);
        let mut b=mixed::FaultSinkQueue::new(capacity);
        let mut c=stock::TelemetryRing::new(capacity);
        let mut d=mixed::TelemetryRing::new(capacity);
        let batch=if n==0{4102}else{1+random.next()%32};
        for _ in 0..3 {
            for _ in 0..batch.min(trials-n) {
                let x=random.next() as u32;
                let y=random.next() as u32;
                let z=random.next() as u32;
                let frame=random.next() as u64;
                let id=stock::ReleaseId{sequence:frame,manifest_sha256:[x as u8;32]};
                let release_id=format!("β/{x}");
                let identity=ReleaseIdentity{release_id:release_id.clone(),binary_digest:y.to_string(),
                    bundle_digest:z.to_string(),platform:"test".into(),target_arch:"".into()};
                let fault=match random.next()%5 {
                    0=>ContractPlanSite{site_id:y,refusal_code:release_id.clone()},
                    1=>IbexBytecode{module_id:x,bytecode_offsets:vec![y,z,x],error_code:z.to_string()},
                    2=>RustPanic{file_id:x,line:y,column:z},
                    3=>GameFatal{frame,site_id:y,code:z.to_string()},
                    _=>OtaRollback(RollbackEvent{demoted_release:id,
                        recovered_to:if n%2==0{stock::ActiveRelease::Embedded}else{stock::ActiveRelease::Staged(id)},
                        reason:stock::RollbackReason::ExplicitReportUnhealthy,abnormal_exit_count:x}),
                };
                let record=FaultRecord{identity,timestamp_ms:random.next() as u64,fault};
                a.push(record.clone());
                b.push(record);
                assert_eq!((a.len(),a.is_empty()),(b.len(),b.is_empty()),"{n} {capacity}");
                let opt=|k|match (n+k)%5{0=>None,1=>Some(0),2=>Some(u32::MAX),_=>Some(y)};
                let sample=TelemetrySample{release_id,cold_start_ms:x,hitch_ratio_ppm:y,
                    memory_pressure_level:z as u8,ota_rollbacks:z,game_late_frame_ppm:opt(0),
                    game_thermal_transitions:opt(1),game_gpu_stalls:opt(2),game_asset_load_p95_ms:opt(3)};
                c.record(sample.clone());
                d.record(sample);
                n+=1;
            }
            if random.next()%16==0 {
                assert_eq!(a.clone().drain(),b.clone().drain(),"{n} {capacity}");
                assert_eq!(c.clone().flush(),d.clone().flush(),"{n} {capacity}");
            }
            assert_eq!(a.drain(),b.drain(),"{n} {capacity}");
            assert_eq!(c.flush(),d.flush(),"{n} {capacity}");
            assert!(b.is_empty());
        }
    }
    [n,n]
}
