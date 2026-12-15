// Built as a regular example in scratch for both implementations.
#![allow(dead_code)]
#[path = "../tests/common/mod.rs"]
mod common;
use common::*;
use exact_delivery::*;
use std::path::Path;

fn run(store:&mut Delivery,f:&Fixture,mode:&str)->Result<()> {
    let bundle=f.manifest(&[("plan",b"staged")]);
    let input=f.signed(1,&bundle);
    let id=store.stage_update(input.input(),SCHEMA)?;
    let blob=blob(b"staged");
    if mode=="cancel" {
        let mut other=f.open_at(Path::new("store"));
        let next=f.signed(2,&bundle);
        return store.stage_blob(id,blob.sha256,CallbackReader {
            action:Some(||{other.stage_update(next.input(),SCHEMA).unwrap();}),
            bytes:b"staged",
        })
    }
    store.stage_blob(id,blob.sha256,&b"staged"[..])?;
    store.activate_at(id,SCHEMA,||Some(NOW))?;
    let attempt=store.begin_launch(SCHEMA)?.boot_id.unwrap();
    store.mark_first_pixel(attempt,101)?;
    store.report_unhealthy(attempt,"probe",SCHEMA,102)?;
    store.prune_unreferenced()?;
    Ok(())
}

fn main(){
    let mode=std::env::args().nth(1).unwrap();
    let f=Fixture::new();
    if mode=="reopen" {
        let result=f.try_open_at(Path::new("store")).and_then(|mut s|{
            let launch=s.begin_launch(SCHEMA)?;
            let q=s.quarantined()?;
            let bundle=f.manifest(&[("plan",b"staged")]);
            let input=f.signed(1,&bundle);
            let retry=s.stage_update(input.input(),SCHEMA).and_then(|id|s.missing_blobs(id));
            Ok((launch,q,retry))
        });
        println!("{result:?}");
        return
    }
    eprintln!("TRACE_PID {}",std::process::id());
    let mut store=f.open_at(Path::new("store"));
    eprintln!("TRACE_BEGIN");
    let result=run(&mut store,&f,&mode);
    eprintln!("TRACE_END");
    println!("{result:?}");
}
