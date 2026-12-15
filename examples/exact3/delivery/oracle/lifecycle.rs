use super::common::*;
use exact_delivery::Error;

pub fn replay(){
    for mode in 0..6{
        let f=Fixture::new();
        let mut s=f.open();
        if mode!=0 {f.install(&mut s,1,&[("a",b"data")]);}
        let launch=s.begin_launch(SCHEMA).unwrap();
        let gen=s.open_generation(launch.active).unwrap();
        if mode==2{s.mark_first_pixel(launch.boot_id.unwrap(),100).unwrap();}
        let token=s.suspend(&launch,gen).unwrap();
        let other=Fixture::new();
        if mode==3{s=other.open();}
        if mode==5{f.install(&mut s,2,&[("a",b"other")]);}
        let result=s.resume(&token,if mode==4{SCHEMA+1}else{SCHEMA});
        let status=match result{
            Ok(_)=>8,Err(Error::StoreOwner)=>9,Err(Error::StaleRelease)=>10,
            Err(Error::Schema(_))=>11,other=>panic!("error {:?}",other.err())
        };
        println!("del_expect_resume(mode: {mode})=={status}");
    }
    for first in [false,true]{
        for now in [99,100,30099,30100,u64::MAX]{
            let f=Fixture::new();
            let mut s=f.open();
            let id=f.install(&mut s,1,&[]);
            let attempt=boot(&mut s,id);
            if first{s.mark_first_pixel(attempt,100).unwrap();}
            let result=s.report_unhealthy(attempt,"failed",SCHEMA,now);
            let code=match result{
                Ok(_)=>7,Err(Error::BootStage)=>8,Err(Error::BootTime)=>9,
                other=>panic!("{other:?}"),
            };
            println!("del_expect_report(post: {first},now: {now})=={code}");
        }
    }
}
