use super::*;
#[test]
fn round_trip() {
    let mut b = exact_plan::builder::PlanBuilder::new(0, 0);
    let text = b.primitive(exact_plan::TypeKind::String);
    let id = b.source("provider", &[], text);
    b.module(id, ("bridge", "local/m"), "send", true, false, "", "", "");
    b.source("run", &[], text);
    let src = r#"
        let settle;
        export function run(){
            __exact_turn_host('local/m#send','{}');
            return new Promise(resolve=>{settle=resolve;});
        }
        export function __exactLocalPump(){
            const response=__exact_turn_host('poll','');
            if(!response)return false;
            settle(response);
            return true;
        }
    "#;
    let bytes = exact_js_ibex_compile::compile_module("local.js", src)
        .unwrap()
        .bytes;
    let plan = b.finish().unwrap();
    let mut host = Host::new(&plan).unwrap();
    let mut carrier =
        IbexAppCarrier::from_plan(plan, bytes, crate::EngineConfig::default())
            .unwrap();
    let mut log = Vec::new();
    for result in [
        Ok(Value::str("answer").to_bytes()),
        Err("cancel".to_owned()),
    ] {
        let mut call = carrier.start_local_call("run", &Value::list(vec![]).to_bytes());
        assert!(call.take_reply().is_none());
        let requests = call.take_requests();
        assert_eq!(requests.len(), 1);
        let id = requests[0].id;
        log.push(format!("{requests:?}"));
        log.push(call.complete(id + 1, Err("late".into())).unwrap_err());
        call.complete(id, result).unwrap();
        let Some(Reply::Called(Ok(bytes))) = call.take_reply() else {
            panic!("missing local reply")
        };
        log.push(Value::from_bytes(&bytes).unwrap().text().into());
        log.push(call.complete(id, Err("again".into())).unwrap_err());
    }
    // The test profile checks integer overflow. Enter the final two states
    // directly instead of making 2^64 requests.
    host.next = u64::MAX - 1;
    let last = host.request("local/m#send", "{}").unwrap();
    assert_eq!(last, u64::MAX.to_string());
    log.push(last);
    log.push(overflow(|| { let _ = host.request("local/m#send", "{}"); }));
    carrier.retire_replacements = usize::MAX;
    carrier.engine.retired = Some("test retirement".into());
    let args = Value::list(vec![]).to_bytes();
    log.push(overflow(|| { let _ = carrier.invoke_bytes("run", &args); }));
    assert_eq!(carrier.retire_replacements, usize::MAX);
    assert!(carrier.engine.retired.is_none());
    std::fs::write(std::env::var("IBX_LOCAL_TRACE").unwrap(), log.join("\n")).unwrap();
}

fn overflow(f: impl FnOnce()) -> String {
    let err = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).unwrap_err();
    let message = err.downcast_ref::<&str>().copied()
        .or_else(|| err.downcast_ref::<String>().map(String::as_str)).unwrap();
    assert_eq!(message, "attempt to add with overflow");
    message.into()
}
