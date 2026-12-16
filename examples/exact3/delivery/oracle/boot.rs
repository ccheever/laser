use super::common::*;
use exact_delivery::{ActiveRelease,Error,PriorTermination};
pub fn replay(){
    let f=Fixture::new();
    let mut store=f.open();
    let id=f.install(&mut store,1,&[("plan",b"data")]);
    let attempt=boot(&mut store,id);
    store.mark_first_pixel(attempt,10).unwrap();
    let marker=store.crash_marker(attempt).unwrap();
    for now in [9,10,30_009,30_010,30_011,u64::MAX] {
        let ok=marker.mark(now);
        println!("del_window(first: 10,now: {now})=={ok}");
    }
    for action in [1,2,5,6] {
        for now in [9,10,30_009,30_010] {
            let f=Fixture::new();
            let mut store=f.open();
            let id=f.install(&mut store,1,&[("plan",b"data")]);
            let attempt=boot(&mut store,id);
            store.mark_first_pixel(attempt,10).unwrap();
            let result=match action {
                1=>store.mark_first_pixel(attempt,now),
                2=>store.mark_abnormal_exit(attempt,now),
                5=>store.mark_healthy(attempt,now),
                _=>store.report_unhealthy(attempt,"fail",SCHEMA,now).map(|_|()),
            };
            let code=match result{
                Ok(())=>0,Err(Error::BootStage)=>1,Err(Error::BootTime)=>2,
                other=>panic!("{other:?}"),
            };
            let r:serde_json::Value=serde_json::from_slice(&f.record()).unwrap();
            let crash=r["p"]["stage"]["PostFirstPixel"]["crashed"].as_bool().unwrap_or_default();
            println!("del_expect_change(action: {action},now: {now},code: {code},crash: {crash},stable: {})",r["s"]);
        }
    }
    for epoch in [0u64,1,9,10,99,100,u64::MAX] {
        println!("del_expect_launch_name(epoch: {epoch},want: b\"launch-{epoch}.lock\")");
    }
    for action in [3,4] {
        for post in [false,true] {
            let f=Fixture::new();
            let mut store=f.open();
            let id=f.install(&mut store,1,&[("plan",b"data")]);
            let attempt=boot(&mut store,id);
            if post {store.mark_first_pixel(attempt,10).unwrap();}
            if action==3 {store.mark_clean_exit(attempt).unwrap();}
            else {store.mark_backgrounded(attempt).unwrap();}
            let r:serde_json::Value=serde_json::from_slice(&f.record()).unwrap();
            let stage=&r["p"]["stage"];
            let closed=stage=="Closed";
            let armed=stage["PreFirstPixel"]["armed"].as_bool().unwrap_or_default();
            let release=matches!(store.mark_first_pixel(attempt,11),Err(Error::StaleBoot));
            println!("del_exit(action: {action},post: {post},release: {release},armed: {armed},closed: {closed})");
        }
    }
    for mode in 0..5 {
        let f=Fixture::new();
        let mut store=f.open();
        let id=f.install(&mut store,1,&[("plan",b"data")]);
        let mut attempt=boot(&mut store,id);
        for pass in 0..2 {
            match mode {
                2=>store.mark_backgrounded(attempt).unwrap(),
                3=>{store.mark_abnormal_exit(attempt,0).unwrap();store.mark_backgrounded(attempt).unwrap();}
                4=>store.mark_clean_exit(attempt).unwrap(),
                _=>{}
            }
            store=f.restart(store);
            let prior=if mode==1 {PriorTermination::OsTermination(attempt)} else {PriorTermination::Unknown};
            let launch=store.begin_launch_with_termination(SCHEMA,prior).unwrap();
            if let Some(next)=launch.boot_id {attempt=next;}
            let r:serde_json::Value=serde_json::from_slice(&f.record()).unwrap();
            let embedded=launch.active==ActiveRelease::Embedded;
            println!("del_expect_prior(mode: {mode},pass: {pass},embedded: {embedded},streak: {},epoch: {},last: {})",r["n"],r["epoch"],r["id"]);
        }
    }
}
