use super::common::*;
use exact_delivery::Error;

pub fn replay(){
    for mode in 0..8 {
        let f=Fixture::new();
        let mut store=f.open();
        let mut m=f.manifest(&[("plan",b"data")]);
        if mode==1 { m.runtime_abi+=1; }
        let mut signed=f.signed(1,&m);
        if mode==2 {signed.manifest.pop();}
        if mode==3 {signed.targets[0]^=1;}
        let result=store.stage_update(signed.input(),SCHEMA).and_then(|id|{
            if mode==4 {store.stage_update(signed.input(),SCHEMA)?;}
            if mode!=5 {store.stage_blob(id,blob(b"data").sha256,&b"data"[..])?;}
            store.activate_at(id,SCHEMA,||Some(if mode==6 {NOW+10} else {NOW}))?;
            if mode==7 {store.activate_at(id,SCHEMA,||None)?;}
            Ok(())
        });
        let status=match result{
            Ok(())=>100,Err(Error::MissingBlobs)=>105,Err(Error::Trust(_)|Error::ManifestLength|Error::Envelope(_))=>101,
            other=>panic!("{other:?}"),
        };
        let boot:serde_json::Value=serde_json::from_slice(&f.record()).unwrap();
        println!("del_expect_update(mode: {mode},status: {status},installed: {},floor: {})",boot["st"],boot["tv"]);
    }
}
