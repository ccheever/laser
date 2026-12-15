use super::common::*;
use exact_delivery::{host::*,ActiveRelease,PriorTermination,Error};
pub fn replay(){
    for mode in 0..5{
        let f=Fixture::new();
        let state=f.bootstrap();
        let mut session=HostSession::launch(HostConfig{
            store_root:f.dir.path().into(),embedded_dir:f.embedded.directory.clone(),envelope:f.envelope.clone(),
            embedded_schema:schema(),embedded_assets:Default::default(),schema_version:SCHEMA,
            bootstrap:BootstrapTrust{domain:state.domain,channel:state.channel,root_version:state.root_version,
                root_text:String::from_utf8(state.root_bytes).unwrap(),targets_seq_floor:0,time_floor:0}
        },PriorTermination::Unknown).unwrap();
        let mut blobs=std::collections::BTreeMap::new();
        let mut m=f.manifest(&[("a",b"data"),("b",b"content")]);
        if mode!=1{blobs.insert(blob(b"data").sha256,b"data".to_vec());}
        blobs.insert(blob(b"content").sha256,b"content".to_vec());
        if mode==2 {blobs.insert([0;32],vec![]);}
        if mode==3 {m.assets.clear();blobs.clear();}
        let signed=f.signed(1,&m);
        let mut update=signed.input();
        if mode==4{update.now=None;}
        let result=session.stage_and_activate(update,&blobs,||Some(NOW));
        let code=match result{
            Ok(_)=>10,Err(Error::MissingBlobs)=>12,Err(Error::UnexpectedBlob)=>11,Err(Error::Trust(_))=>13,
            other=>panic!("{other:?}"),
        };
        println!("del_expect_bundle(mode: {mode})=={code}");
    }
    let f=Fixture::new();
    let mut store=f.open();
    let id=f.install(&mut store,1,&[]);
    for mode in 0..3{
        let mut staged=id;
        if mode==2{staged.sequence+=1;}
        let selection=if mode==0{ActiveRelease::Embedded}else{ActiveRelease::Staged(staged)};
        let res=store.open_generation(selection);
        let status=match res{
            Ok(_) if mode==0=>9, Ok(_)=>7,Err(Error::StaleRelease)=>10,_=>panic!()
        };
        println!("del_expect_generation(mode: {mode})=={status}");
    }
}
