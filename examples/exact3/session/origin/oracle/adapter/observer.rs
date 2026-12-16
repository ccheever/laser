// The source, fixture and wait helper come from the real module test.
// A registered in-process module exercises publication without a TS build.
use exact_engine_api::{Engine,Reply};
use exact_engine_carrier::{Answered as Carried,Asked,Heard};
use exact_plan::Value;
use exact_session::{api::{Answer,Op,Until},built_carrier,client::Client,
    AppCarriers,Hosts,Started,test_driver::start_observed_module_collection};
use std::{fs,path::{Path,PathBuf},sync::mpsc,time::Duration};

#[test]
fn registered_observer(){
    let mut lines=String::new();
    for case in 0..4 {
        let dir=tempfile::tempdir().unwrap();
        let session=dir.path().join("session");
        let app=fixture(dir.path(),SOURCE);
        if case==0 {
            let notes=Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/origin-notes");
            fs::copy(notes.join("app.contract"),app.join("app.contract")).unwrap();
            fs::copy(notes.join("app.json"),app.join("app.json")).unwrap();
            fs::remove_file(app.join("app.ts")).unwrap();
        }
        let carriers=if case<2 {
            AppCarriers::from(built_carrier())
        }else{
            AppCarriers::with_module(built_carrier(),move|_,_,hear|{
                if case==2 { return Err("module start refused".into()); }
                Ok(move|asked:Asked|{
                    hear(Heard::Answered(Carried{key:asked.key,
                        reply:Reply::Called(Ok(Value::str("Module title").to_bytes()))}));
                })
            }).with_collection_module()
        };
        let (tx,rx)=mpsc::channel();
        let started=start_observed_module_collection(&session,&app,Hosts::default(),carriers,move|r|tx.send(r).unwrap());
        if case<3 {
            let why=started.err().expect("startup refused");
            assert_eq!(why,["the check needs an app source","Register an app.ts module carrier.","module start refused"][case]);
            assert!(rx.try_recv().is_err());
            lines.push_str(&format!("{case} {why}\n"));
        }else{
            let Started::New(handle)=started.unwrap() else{panic!("attached")};
            let mut client=Client::connect(&session).unwrap();
            client.open("/").unwrap();
            shows(&client,"heading","Module title");
            let closed=client.call(Op::Close).unwrap();
            assert!(matches!(closed,Answer::Closed(_)));
            handle.join();
            let n=rx.recv_timeout(Duration::from_secs(5)).unwrap().unwrap();
            assert!(rx.try_recv().is_err());
            lines.push_str(&format!("{case} {n}\n"));
        }
    }
    fs::write(std::env::var("SES_ORIGIN_OBSERVER").unwrap(),lines).unwrap();
}
