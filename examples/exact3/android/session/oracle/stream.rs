use exact_android_session::{Drain,Loan};
use exact_engine_worker::Notification;

fn stream_controls()->usize {
    const CHUNK:usize=1<<20;
    let mut count=0;
    for n in [0,1,CHUNK-1,CHUNK,CHUNK+1,2*CHUNK+3] {
        let mut value="a".repeat(n.saturating_sub(1));
        if n>0 { value.push('β'); }
        let refusal=exact_engine_api::Refusal{reason:exact_location::Reason::Table,
            detail:value.clone(),fix:"try again"};
        let notifications=vec![
            Notification::Opened{sequence:u64::MAX,result:Ok(value.clone())},
            Notification::Opened{sequence:1,result:Err(refusal)},
            Notification::Verdict{sequence:2,verdict:exact_engine_api::Verdict::Delayed},
            Notification::Stopped{unrun:(0..n as u64/8+1).collect(),panicked:true},
        ];
        let d=Drain{revision:Err(value),notifications};
        let stock=d.control_record();
        let actual=d.projected_record();
        assert!(stock==actual,"control mismatch at n={n}, lengths {} vs {}",stock.len(),actual.len());
        count+=1;
    }
    let d=Drain{revision:Ok(Some(Loan{ticket:u128::MAX,header:Default::default()})),notifications:vec![]};
    assert_eq!(d.control_record(),d.projected_record());
    count+1
}
