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
    let carrier =
        IbexAppCarrier::from_plan(b.finish().unwrap(), bytes, crate::EngineConfig::default())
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
    std::fs::write(std::env::var("IBX_LOCAL_TRACE").unwrap(), log.join("\n")).unwrap();
}
