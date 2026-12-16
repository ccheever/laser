use super::{common::*,literal};
use exact_delivery::{host::*,PriorTermination,Error};
pub fn replay(){
    for status in [[0u8,0,0,0],[1,1,1,1],[0,1,2,0],[2,0,1,2],[0,2,0,1]] {
        let f=Fixture::new();
        let mut store=f.open();
        let m=f.manifest(&[("a",b"1"),("b",b"2"),("c",b"3"),("d",b"4")]);
        let signed=f.signed(1,&m);
        let id=store.stage_update(signed.input(),SCHEMA).unwrap();
        let mut data=[b"1",b"2",b"3",b"4"];
        data.sort_by_key(|v|blob(&v[..]).sha256);
        for (bytes,code) in data.iter().zip(status){
            if code!=1{
                store.stage_blob(id,blob(&bytes[..]).sha256,&bytes[..]).unwrap();
                if code==2{std::fs::write(f.blob_path(&bytes[..]),b"x").unwrap();}
            }
        }
        let missing=store.missing_blobs(id).unwrap().iter().map(|b|
            data.iter().position(|v|blob(&v[..])==*b).unwrap() as u8).collect::<Vec<_>>();
        println!("del_expect_missing(status: {},want: {})",literal(&status),literal(&missing));
    }
    for count in 0..4{
        let f=Fixture::new();
        let state=f.bootstrap();
        let mut s=HostSession::launch(HostConfig{
            store_root:f.dir.path().into(),embedded_dir:f.embedded.directory.clone(),envelope:f.envelope.clone(),
            embedded_schema:schema(),embedded_assets:Default::default(),schema_version:SCHEMA,
            bootstrap:BootstrapTrust{domain:state.domain,channel:state.channel,root_version:state.root_version,
                root_text:String::from_utf8(state.root_bytes).unwrap(),targets_seq_floor:0,time_floor:0}
        },PriorTermination::Unknown).unwrap();
        let data:&[(&str,&[u8])]=&[("p",b"data"),("q",b"sample"),("r",b"data")];
        let signed=f.signed(1,&f.manifest(&data[..count]));
        let m=SignedUpdateMetadata{root_chain:vec![],timestamp:Some(String::from_utf8(signed.timestamp).unwrap()),
            targets:String::from_utf8(signed.targets).unwrap(),manifest:String::from_utf8(signed.manifest).unwrap()};
        let r=s.stage_metadata_reply_json(&serde_json::to_vec(&m).unwrap(),NOW).unwrap();
        let value:serde_json::Value=serde_json::from_str(&r).unwrap();
        let mut digest=exact_trust::sha256_bytes(m.manifest.as_bytes()).to_vec();
        let mut lengths=vec![];
        for b in value["missing_blobs"].as_array().unwrap(){
            digest.extend(exact_delivery::decode_hex(b["sha256"].as_str().unwrap()).unwrap());
            lengths.push(b["bytes"].as_u64().unwrap() as u8);
        }
        println!("del_expect_reply(hashes: {},lengths: {},json: {})",literal(&digest),literal(&lengths),literal(r.as_bytes()));
    }
    for found in [false,true]{
        let mut f=Fixture::new();
        if found{f.embedded.assets=std::sync::Arc::new(f.manifest(&[("a",b"data")]).assets);}
        let mut s=f.open();
        let result=s.import_embedded_blob(blob(b"data").sha256,&b"data"[..]);
        let code=match result{Ok(())=>6,Err(Error::UnexpectedBlob)=>7,other=>panic!("{other:?}")};
        println!("del_expect_import(found: {found})=={code}");
    }
}
