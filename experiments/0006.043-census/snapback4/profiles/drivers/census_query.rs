//! Throwaway driver of the shipped expiring-counts fixture's local aggregate.
//! 7,200 rows fit under the unchanged 8,192 examined-row ceiling. No tuning.
#[path = "../tests/common/mod.rs"]
mod common;
use snapback4_core::{Value, value::object};
use snapback4_device::{device::{Device,StreamPage}, memory::MemoryStore};
use serde_json::json;
use std::time::{Duration,Instant,SystemTime,UNIX_EPOCH};
fn unix_ms() -> f64 {SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs_f64()*1000.0}
fn main() {
    let source=include_str!("../../snapback4-lang/tests/fixtures/expiring-counts.q");
    let (mut server,backend)=common::compile(source);
    server.seed((0..7200).map(|n|("receipts".into(),object([
        ("id",Value::Id(format!("r{n:05}"))),("chat",Value::Id("chat".into())),
        ("principal",Value::Id("alice".into())),("state",Value::Int(0)),
        ("visible",Value::Bool(true)),("weight",Value::Int(n%9-4)),("at",Value::Int(0)),
        ("expiresAt",if n<300 {Value::Int(1000)} else {Value::Null}),
    ])))).unwrap();
    let mut device=Device::open_store(MemoryStore::new(),Some(backend)).unwrap();
    let mut after=None;
    let mut wire_bytes=0;
    loop {
        let page=server.snapshot_acquisition_page_at("alice",after.as_deref(),500,500).unwrap();
        let next=page.next.map(|c|c.encode());
        let wire=json!({"snapshot":true,"after":after,"held":page.held,"acquisitions":page.acquisitions,"events":page.events.iter().map(|e|json!({"table":e.table,"kind":e.kind,"id":e.id,"data":e.data.as_ref().map(snapback4_core::wire::to_json)})).collect::<Vec<_>>(),"watermark":page.watermark,"more":next.is_some(),"next":next,"generation":server.generation()});
        wire_bytes+=serde_json::to_vec(&wire).unwrap().len();
        let page:StreamPage=serde_json::from_value(wire).unwrap();
        device.apply(&page,after.is_none()).unwrap();
        if next.is_none() {break;} after=next;
    }
    drop(server);
    device.store().drain();
    println!("INPUT rows=7200 expiring=300 snapshot_wire_bytes={wire_bytes}");
    let start_ms=unix_ms();let start=Instant::now();let mut iterations=0;
    while start.elapsed()<Duration::from_secs(15) {
        let now=if iterations%2==0 {500} else {1000};
        let answer=device.query("unread","alice",&json!({}),now).unwrap();
        assert!(answer.complete,"{answer:?}");
        assert_eq!(answer.data,Value::Int(if now==500 {7200} else {6900}));
        std::hint::black_box(answer);
        iterations+=1;
    }
    let end_ms=unix_ms();
    println!("CENSUS_WINDOW {}",json!({"start_unix_ms":start_ms,"end_unix_ms":end_ms,"iterations":iterations,"elapsed_ms":start.elapsed().as_secs_f64()*1000.0}));
}
