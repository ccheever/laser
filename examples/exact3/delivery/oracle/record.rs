use super::{common::*,literal};

pub fn replay(){
    let f=Fixture::new();
    let mut store=f.open();
    let boot=|b:Vec<u8>|{
        let n=b.iter().rposition(|v|*v!=b' ').unwrap()+1;
        println!("del_expect_boot(data: {},expected: {})",literal(&b[..n]),literal(&b));
    };
    let frame=|b:Vec<u8>|{
        let end=b[..383].iter().rposition(|v|*v!=b' ').unwrap()+1;
        println!("del_expect_frame(head: {},body: {},expected: {})",literal(&b[1..end]),literal(&b[384..b.len()-1]),literal(&b));
    };
    boot(f.record());
    frame(f.trust());
    let id=f.install(&mut store,1,&[("plan",b"x")]);
    frame(std::fs::read(f.dir.path().join("stage.json")).unwrap());
    boot(f.record());
    let launch=store.begin_launch(SCHEMA).unwrap();
    store.mark_first_pixel(launch.boot_id.unwrap(),4).unwrap();
    boot(f.record());
    assert_eq!(launch.active,exact_delivery::ActiveRelease::Staged(id));
    drop(store);
    let original=f.record();
    let mut json:serde_json::Value=serde_json::from_slice(&original).unwrap();
    let expected=exact_delivery::decode_hex(json["o"].as_str().unwrap()).unwrap();
    for at in [0,15,31,32] {
        let mut bytes=expected;
        if at<32 {bytes[at]^=1;}
        json["o"]=serde_json::Value::String(exact_delivery::encode_hex(bytes));
        let mut data=serde_json::to_vec(&json).unwrap();
        assert!(data.len()<=original.len());
        data.resize(original.len(),b' ');
        std::fs::write(f.dir.path().join("record.json"),data).unwrap();
        let ok=match f.try_open_at(f.dir.path()){
            Ok(_)=>true, Err(exact_delivery::Error::StoreOwner)=>false,
            Err(e)=>panic!("{e:?}"),
        };
        println!("del_expect_owner(owner: {},expected: {})=={ok}",literal(&bytes),literal(&expected));
    }
}
