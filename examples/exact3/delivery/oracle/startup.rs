use super::{common::*,literal};
use exact_delivery::{DeliveryBootstrap,Error};
pub fn replay(){
    for name in ["lock","LOCK","Trust.json","tmp","Tmp","bLoBs","releases","release","crash","stage.json","launch-9","launch",".tmpABC","quarantine-z","my-assets"]{
        let mut f=Fixture::new();
        f.embedded.directory=f.dir.path().join(name);
        std::fs::create_dir(&f.embedded.directory).unwrap();
        let error=f.try_open_at(f.dir.path()).err();
        assert!(matches!(error,None|Some(Error::Io(_))));
        println!("del_reserved(name: {},initializing: false)=={}",literal(name.as_bytes()),error.is_some());
    }
    for mode in 0..7{
        let f=Fixture::new();
        let b=f.bootstrap();
        let json=serde_json::json!({"origin":if mode==1{"http://test.app"}else{"https://test.app"},
            "domain":if mode==2{"wrong"}else{&b.domain},"channel":b.channel,
            "root_version":if mode==3{2}else{b.root_version},"root_text":String::from_utf8(b.root_bytes).unwrap(),
            "target":"x","runtime_abi":1,"plan_format":3,"schema_version":SCHEMA});
        let mut bytes=serde_json::to_vec(&json).unwrap();
        if mode==4{bytes.resize(32769,32);}
        let result=if mode==5{DeliveryBootstrap::parse_for_launch(&bytes)}else{
            DeliveryBootstrap::parse_and_validate_at(&bytes,if mode==6{0}else{NOW})};
        let code=match result{
            Ok(_)=>6,Err(Error::Bootstrap(msg)) if msg.starts_with("delivery.json")=>7,
            Err(Error::Bootstrap(msg)) if msg.starts_with("origin")=>8,Err(Error::Bootstrap(_))=>9,
            Err(Error::Trust(_))=>10,other=>panic!("{other:?}")
        };
        println!("del_expect_bootstrap(mode: {mode},length: {})=={code}",bytes.len());
    }
    for n in 0..5{
        let mut f=Fixture::new();
        if n==1{f.embedded.schema.min_read+=1;}
        if n==2{f.embedded.schema.max_read-=1;}
        if n==3{f.embedded.schema.min_read-=1; f.embedded.schema.writes-=1;}
        if n==4{f.embedded.schema.max_read+=1; f.embedded.schema.writes+=1;}
        let s=f.embedded.schema;
        let code=match f.try_open_at(f.dir.path()){Ok(_)=>18,Err(Error::Schema(_))=>20,_=>panic!()};
        println!("del_expect_open(low: {},high: {},writes: {})=={code}",s.min_read,s.max_read,s.writes);
    }
}
