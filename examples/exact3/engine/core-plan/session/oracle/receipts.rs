use exact_core::{CoreFault,HostPublication};
use exact_core_plan::StyleColumn;

// Exercise the real session wrappers and preserve every intermediate
// public state. The external reader in the busy case makes freeze fail.
pub fn cases() {
    let plan=contract::compile("component App:\n  view:\n    text \"host\"\n").unwrap();
    for (i,id) in [0u64,1,7,u64::MAX].into_iter().enumerate() {
        for busy in [false,true] {
            for present in [false,true] {
                let links=exact_core_link::dynamic(StyleColumn::Web);
                let mut session=exact_core_plan::boot_selected(&plan,1,Default::default(),"/",0.,links).unwrap();
                let external=busy.then(||session.take_revision().unwrap());
                let other=id.wrapping_add(1);
                let mut host=HostPublication::default();
                let mut args=Vec::new();
                let trace=format!("receipt_{i}");
                for (op,revision) in [
                    (0,1),(3,id),(1,id),(1,other),(2,0),(0,0),(3,other),
                    (if present {3} else {4},id),(3,id),(4,id),(0,1),
                    (1,other),(3,id),(4,other),(1,id),(3,id),
                ] {
                    let result=match op {
                        0=>{host.changed(revision!=0);Ok(())}
                        1=>session.taken(&mut host,Some(revision)),
                        2=>session.taken(&mut host,None),
                        _=>session.settle_receipt(&mut host,revision,op==3),
                    };
                    let stale=matches!(result,Err(CoreFault::StaleBase));
                    assert!(result.is_ok() || stale);
                    args.extend([op,revision]);
                    super::record(&trace,189,"",&args,&[u64::from(busy)],0,&[
                        u64::from(stale),u64::from(host.dirty()),u64::from(host.routed()),
                        u64::from(host.recovering()),u64::from(host.in_flight()),host.acknowledged_revision()
                    ]);
                }
                if let Some(rev)=external {session.acknowledge(rev.epoch).unwrap();}
            }
        }
    }
}
