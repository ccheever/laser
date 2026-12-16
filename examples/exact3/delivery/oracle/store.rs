use super::{common::*,literal,Stage,TrustCheckpoint,SignedStage};
use exact_delivery::ReleaseId;
use exact_delivery::Error;

pub fn replay(){
    for mode in 0..4 {
        for data in [&[][..], &[0,9,10,99,100,254,255][..], &[255;64][..]] {
            let time=mode&1!=0;
            let has=mode&2!=0;
            let ts=data.iter().rev().copied().collect::<Vec<_>>();
            let value=SignedStage{timestamp:(time && has).then(||ts.clone()),targets:data.to_vec()};
            println!("del_expect_signed(automated: {time},present: {has},stamp: {},targets: {},want: {})",
                literal(&ts),literal(data),literal(&serde_json::to_vec(&value).unwrap()));
        }
    }
    for n in [0u64,9,10,100,u32::MAX as u64+1,u64::MAX] {
        let a=std::array::from_fn(|i|(i as u8).wrapping_add(n as u8));
        let b=std::array::from_fn(|i|255-i as u8);
        let id=ReleaseId{sequence:!n,manifest_sha256:a};
        let stage=Stage{epoch:n,id,root_version: n^5,manifest_bytes:n|8,trust_sha256:b};
        let trust=TrustCheckpoint{owner:b,digest:a,root_version:n,targets_floor:!n,time_floor:n^7};
        println!("del_expect_headers(epoch: {n},seq: {},root: {},size: {},time: {},a: {},b: {},stage: {},trust: {})",
            !n,n^5,n|8,n^7,literal(&a),literal(&b),
            literal(&serde_json::to_vec(&stage).unwrap()),literal(&serde_json::to_vec(&trust).unwrap()));
        println!("del_expect_name(n: {n},want: {})",literal(format!("quarantine-{n}.json").as_bytes()));
    }
    for codes in [[0u8,0,0,0],[1,1,1,1],[0,2,1,3],[2,0,3,0],[3,2,1,0]] {
        // Restage real receipts. Keep a handle while measuring replacement
        // so the filesystem cannot immediately recycle an unlinked inode.
        use std::{fs,os::unix::fs::MetadataExt};
        let f=Fixture::new();
        let mut store=f.open();
        let m=f.manifest(&[("a",b"1"),("b",b"2"),("c",b"3"),("d",b"4")]);
        let signed=f.signed(1,&m);
        let id=store.stage_update(signed.input(),SCHEMA).unwrap();
        let dir=f.dir.path().join("releases").join(exact_delivery::encode_hex(id.manifest_sha256));
        let mut names=m.assets.values().map(|b|dir.join(exact_delivery::encode_hex(b.sha256))).collect::<Vec<_>>();
        names.sort();
        let before=names.iter().zip(codes).map(|(p,code)|{
            let file=fs::File::open(p).unwrap();
            match code{
                1=>fs::remove_file(p).unwrap(),
                2=>fs::write(p,2u64.to_le_bytes()).unwrap(),
                3=>{fs::remove_file(p).unwrap();std::os::unix::fs::symlink("missing",p).unwrap();},
                _=>{}
            }
            file
        }).collect::<Vec<_>>();
        assert_eq!(store.stage_update(signed.input(),SCHEMA).unwrap(),id);
        let mut expected=Vec::new();
        for (i,p) in names.iter().enumerate(){
            assert_eq!(fs::read(p).unwrap(),1u64.to_le_bytes());
            if before[i].metadata().unwrap().ino()!=fs::metadata(p).unwrap().ino(){expected.push(i as u8);}
        }
        println!("del_expect_repairs(codes: {},want: {})",literal(&codes),literal(&expected));
    }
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
