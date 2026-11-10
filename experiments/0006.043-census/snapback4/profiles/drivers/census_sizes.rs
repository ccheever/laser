//! Inspect the exact existing diet fixture's generated JSON sizes and schema.
use serde_json::json;
use snapback4_device::{device::{Backend,Device},memory::{Change,MemoryStore}};
use snapback4_core::value::{object,Value};
fn main() {
    let compiled=snapback4_lang::compile(&[("chat.q".into(),include_str!("../../../apps/chat/snapback/schema.q").into())]);
    assert!(compiled.diagnostics.is_empty());
    let backend=Backend {generation:1,schema:compiled.schema,programs:compiled.programs.into_iter().map(|p|p.program).collect()};
    let fresh=Device::open_store(MemoryStore::new(),Some(backend.clone())).unwrap();
    let mut kept=fresh.store().drain();let meta_changes=kept.len();let mut tagged_rows_bytes=0;
    for n in 0..100_000 {
        let id=format!("msg{n:06}");
        let row=object([("id",Value::Id(id.clone())),("conversationId",Value::Id("c1".into())),("authorId",Value::Id("dev:alice".into())),("body",Value::String(format!("message {n}"))),("at",Value::Int(n))]);
        let image=serde_json::to_string(&row).unwrap();tagged_rows_bytes+=image.len();
        kept.push(Change {s:'r',k:serde_json::to_string(&("messages",id)).unwrap(),v:Some(image)});
    }
    let kept_bytes=serde_json::to_string(&kept).unwrap().len();
    let tables=backend.schema.tables.iter().map(|(name,t)|json!({"table":name,"columns":t.columns.keys().collect::<Vec<_>>(),"indexes":t.indexes.iter().map(|(name,i)|json!({"name":name,"components":i.components.len()})).collect::<Vec<_>>()})).collect::<Vec<_>>();
    println!("{}",json!({"fixture":"diet_timing::diet_hot_paths","restored_rows":100000,"tagged_rows_bytes":tagged_rows_bytes,"kept_json_bytes":kept_bytes,"metadata_changes":meta_changes,"tables":tables}));
}
