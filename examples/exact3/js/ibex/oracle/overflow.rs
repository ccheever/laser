// Run with opposite debug-assertions and overflow-checks settings. Save
// result and observable state even when the native operation unwinds.
use super::*;
use std::panic::{catch_unwind,AssertUnwindSafe};

fn capture<T: std::fmt::Debug>(f: impl FnOnce()->T,checked:bool)->String {
    match catch_unwind(AssertUnwindSafe(f)) {
        Ok(x)=>{ assert!(!checked); format!("{x:?}") }
        Err(e)=>{
            assert!(checked);
            let message=e.downcast_ref::<&str>().copied()
                .or_else(||e.downcast_ref::<String>().map(String::as_str)).unwrap();
            assert_eq!(message,"attempt to add with overflow");
            message.into()
        }
    }
}
#[test]
fn counter_profiles_only(){
    let checked=std::env::var("IBX_CHECKED").unwrap()=="true";
    assert_ne!(checked,cfg!(debug_assertions));
    let mut b=exact_plan::builder::PlanBuilder::new(0,0);
    let text=b.primitive(exact_plan::TypeKind::String);
    let id=b.source("provider",&[],text);
    b.module(id,("bridge","local/m"),"send",true,false,"","","");
    b.source("run",&[],text);
    let bytes=exact_js_ibex_compile::compile_module("counter.js","export function run(){return 'ok';}").unwrap().bytes;
    let plan=b.finish().unwrap();
    let mut host=Host::new(&plan).unwrap();
    let mut carrier=IbexAppCarrier::from_plan(plan,bytes,crate::EngineConfig::default()).unwrap();
    let request=|h:&mut Host|h.request("local/m#send","{}");
    assert_eq!(request(&mut host).unwrap(),"1");
    host.next=u64::MAX-1;
    assert_eq!(request(&mut host).unwrap(),u64::MAX.to_string());
    let mut trace=vec![capture(||request(&mut host),checked)];
    if !checked {
        assert_eq!(host.next,0);
        assert_eq!(request(&mut host).unwrap(),"1");
    } else {
        assert_eq!(host.next,u64::MAX);
    }
    let mut pending=host.pending.keys().copied().collect::<Vec<_>>();
    pending.sort_unstable();
    let requests=host.requests.iter().map(|r|r.id).collect::<Vec<_>>();
    trace.push(format!("next={} pending={pending:?} issued={requests:?}",host.next));
    carrier.retire_replacements=usize::MAX;
    carrier.engine.retired=Some("test retirement".into());
    let args=Value::list(vec![]).to_bytes();
    trace.push(capture(||carrier.invoke_bytes("run",&args),checked));
    assert_eq!(carrier.retire_replacements,if checked {usize::MAX}else{0});
    assert!(carrier.engine.retired.is_none());
    trace.push(format!("replacements={} retired={:?}",carrier.retire_replacements,carrier.engine.retired));
    std::fs::write(std::env::var("IBX_COUNTER_TRACE").unwrap(),trace.join("\n")).unwrap();
}
