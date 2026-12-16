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
    for (domain,channel) in [("",""),("d:1","channel"),("例","β:🔑")] {
        for low in [None,Some(0),Some(u32::MAX)] {
            for id in [None,Some(""),Some("id:🚀")] {
                let b:DeliveryBootstrap=serde_json::from_value(serde_json::json!({
                    "origin":"","domain":domain,"channel":channel,"root_version":0,"root_text":"",
                    "target":"","runtime_abi":0,"plan_format":0,"schema_version":7,
                    "min_schema_version":low,"embedded_bundle_id":id})).unwrap();
                let schema=exact_delivery::Schema{min_read:0,max_read:7,writes:7};
                let e=b.into_host_config(Default::default(),Default::default(),schema,Default::default()).envelope;
                println!("del_expect_config(schema: 7,low: {},has_min: {},has_id: {},id: {},domain: {},channel: {},want: {},floor: {})",
                    low.unwrap_or_default(),low.is_some(),id.is_some(),literal(id.unwrap_or_default().as_bytes()),
                    literal(domain.as_bytes()),literal(channel.as_bytes()),literal(e.embedded_bundle_id.as_bytes()),e.min_schema_version);
            }
        }
    }
    for mode in 0..3 {
        for relative in [false,true] {
            let f=Fixture::new();
            let b=f.bootstrap();
            let base=f.dir.path();
            let root=base.join("launch-store");
            let cfg:DeliveryBootstrap=serde_json::from_value(serde_json::json!({
                "origin":"https://test.app","domain":b.domain,"channel":b.channel,
                "root_version":b.root_version,"root_text":String::from_utf8(b.root_bytes).unwrap(),
                "target":"x","runtime_abi":1,"plan_format":3,"schema_version":SCHEMA})).unwrap();
            let mut c=cfg.into_host_config(root.clone(),f.embedded.directory.clone(),schema(),Default::default());
            if mode==1 && relative {c.store_root="launch-store".into();}
            let bytes=serde_json::to_vec(&c).unwrap();
            use exact_delivery::{host::HostSession,PriorTermination::Unknown};
            let assets=if relative {b"".as_slice()}else{b"{}"};
            let result=match mode {
                0=>HostSession::launch_json(&bytes,Unknown),
                1=>HostSession::launch_json_in(&bytes,base,Unknown),
                _=>HostSession::launch_bootstrap_assets_json(&serde_json::to_vec(&cfg).unwrap(),
                    root.clone(),f.embedded.directory.clone(),assets,Unknown),
            };
            assert_eq!(result.unwrap().active_release(),exact_delivery::ActiveRelease::Embedded);
            assert!(root.join("record.json").exists());
            println!("del_launch_fixture(mode: {mode},relative: {},assets: {})",c.store_root.is_relative(),assets.len());
        }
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
