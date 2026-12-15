use super::{common::*,literal};
use exact_delivery::{host::*,ActiveRelease,PriorTermination,ReleaseId,Error};

pub fn replay(){
    for sequence in [0,1,u64::MAX] {
        let id=ReleaseId{sequence,manifest_sha256:[0xbf;32]};
        for staged in [false,true]{
            let release=if staged {ActiveRelease::Staged(id)} else {ActiveRelease::Embedded};
            let json=HostSession::active_release_json(release);
            println!("del_expect_json(status: false,staged: {staged},seq: {sequence},first: 0,pixel: false,healthy: false,json: {})",literal(json.as_bytes()));
        }
    }
    let f=Fixture::new();
    let state=f.bootstrap();
    let mut session=HostSession::launch(HostConfig{
        store_root:f.dir.path().into(),embedded_dir:f.embedded.directory.clone(),envelope:f.envelope.clone(),
        embedded_schema:schema(),embedded_assets:Default::default(),schema_version:SCHEMA,
        bootstrap:BootstrapTrust{domain:state.domain,channel:state.channel,root_version:state.root_version,
            root_text:String::from_utf8(state.root_bytes).unwrap(),targets_seq_floor:0,time_floor:0}
    },PriorTermination::Unknown).unwrap();
    for step in 0..3 {
        if step==1 {session.mark_first_pixel(999).unwrap();}
        if step==2 {session.mark_healthy(31000).unwrap();}
        println!("del_expect_json(status: true,staged: false,seq: 0,first: 999,pixel: {},healthy: {},json: {})",step!=0,step==2,literal(session.status_json().as_bytes()));
    }
    for (now,n) in [(0,0),(0,262145),(1,262144),(1,262145)]{
        let r=session.stage_metadata_json(&vec![0;n],now);
        let code=match r{Err(Error::OversizedMetadata{..})=>2,Err(Error::Trust(_))=>1,Err(Error::Json(_))=>0,_=>panic!()};
        println!("del_host_input(now: {now},bytes: {n},bundle: false)=={code}");
    }
}
