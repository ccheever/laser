//! Throwaway measurement driver: diet_timing.rs's 4,000-row wire apply phase.
//! No product changes or alternative algorithm. A fresh device per snapshot.
use serde_json::json;
use snapback4_device::store::DeviceStore;
use snapback4_device::{device::{Backend, Device}, memory::MemoryStore};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
fn unix_ms() -> f64 { SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs_f64()*1000.0 }
fn main() {
    let compiled = snapback4_lang::compile(&[("chat.q".into(), include_str!("../../../apps/chat/snapback/schema.q").into())]);
    assert!(compiled.diagnostics.is_empty(), "{:?}", compiled.diagnostics);
    let backend = Backend { generation: 1, schema: compiled.schema, programs: compiled.programs.into_iter().map(|p| p.program).collect() };
    let request = json!({"op":"apply", "first":true, "page":{"snapshot":true,"events":(0..4000).map(|n| json!({"table":"messages","kind":"put","id":format!("msg{n:06}"),"data":{"id":format!("msg{n:06}"),"conversationId":"c1","authorId":"dev:alice","body":format!("message {n}"),"at":n}})).collect::<Vec<_>>(),"watermark":1,"generation":1,"more":false}}).to_string();
    println!("INPUT wire_bytes={} rows=4000", request.len());
    let start_ms = unix_ms();
    let start = Instant::now();
    let mut iterations=0;
    while start.elapsed() < Duration::from_secs(15) {
        let mut device = Device::open_store(MemoryStore::new(), Some(backend.clone())).unwrap();
        let reply = snapback4_device::call::call_text(&mut device, &request);
        assert!(reply.get("denied").is_none(), "{reply}");
        assert_eq!(device.store().witness_count("messages").unwrap(),4000);
        std::hint::black_box(&reply);
        // Include publication state disposal: one cold snapshot on each owner.
        drop(device);
        iterations+=1;
    }
    let end_ms=unix_ms();
    println!("CENSUS_WINDOW {}",json!({"start_unix_ms":start_ms,"end_unix_ms":end_ms,"iterations":iterations,"elapsed_ms":start.elapsed().as_secs_f64()*1000.0}));
}
