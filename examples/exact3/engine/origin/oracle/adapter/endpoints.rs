// Separate supplemental binary. The unmodified suite has no direct calls
// to several public clock/selection methods or the unstored tally.
include!("fixtures/served_host.rs");
use exact_engine_origin::{ClockEntries, CollectionLinks, development_plan, reads_elapsed_clock, reads_wall_clock};

#[test]
fn origin_endpoints() {
    let dir=std::path::PathBuf::from(std::env::var_os("EO_OUT").unwrap());
    for b in 0..=255 {
        let entries=ClockEntries::from_bits(b);
        assert_eq!(entries.bits(),b&7);
    }
    for name in ["notebook","projected","flat","mapped","paged"] {
        let bytes=std::fs::read(dir.join(name)).unwrap();
        let plan=development_plan(&bytes,Admission::Open).unwrap();
        let clocks=ClockEntries::for_plan(&plan);
        let links=CollectionLinks::for_plan(plan.declaration());
        let wall=reads_wall_clock(&plan);
        let elapsed=reads_elapsed_clock(&plan);
        assert_eq!(clocks.wall,wall);
        assert_eq!(clocks.elapsed,elapsed||clocks.wake);
        println!("ORACLE {name} {} {wall} {elapsed} {}",clocks.bits(),links.has_projected_order());
    }
    let bytes=std::fs::read(dir.join("flat")).unwrap();
    let mut engine=Collecting::new(&bytes,7,Box::new(Fixed),DEFAULT_VIEWPORT,origin()).unwrap();
    engine.open("/").unwrap();
    present(&mut engine);
    let mut port=ServedPort::new(&CollectionPlan::decode_flat(&bytes,Admission::Open).unwrap(),APP);
    serve(&mut engine,&mut port);
    let work=engine.take_work().pop().unwrap();
    assert_eq!(engine.unstored_replies(),0);
    let reply=Reply::Response{status:200,headers:vec![],body:BODY.to_vec()};
    assert_eq!(engine.deliver(&work.capability,reply),Verdict::Accepted);
    assert_eq!(engine.unstored_replies(),1);
    serve(&mut engine,&mut port);
    assert_eq!(engine.unstored_replies(),0);
}

#[test]
fn origin_recovery() {
    use exact_collection_door::{CollectionReply,OriginRefusal,ReplaceRefusal};
    let dir=std::path::PathBuf::from(std::env::var_os("EO_OUT").unwrap());
    let bytes=std::fs::read(dir.join("flat")).unwrap();
    let mut engine=Collecting::new(&bytes,8,Box::new(Fixed),DEFAULT_VIEWPORT,origin()).unwrap();
    engine.open("/").unwrap();
    present(&mut engine);
    let mut port=ServedPort::new(&CollectionPlan::decode_flat(&bytes,Admission::Open).unwrap(),APP);
    serve(&mut engine,&mut port);
    let work=engine.take_work().pop().unwrap();
    let reply=Reply::Response{status:200,headers:vec![],body:BODY.to_vec()};
    assert_eq!(engine.deliver(&work.capability,reply),Verdict::Accepted);
    let write=engine.take_collection_work().pop().unwrap();
    let error=CollectionReply::Replaced(Err(ReplaceRefusal::Port(OriginRefusal::RecoveryRequired)));
    let verdict=engine.deliver_collection(&write.capability,error);
    println!("ORACLE recovery {verdict:?} {}",engine.unstored_replies());
}
