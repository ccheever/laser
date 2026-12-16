// Same plan, bytecode and interleaving on stock and adapted Ibex.
use super::*;
use std::io::Write;

// INSERT_PROVIDER

#[test]
fn paused_workers() {
    let mut b = exact_plan::builder::PlanBuilder::new(0, 0);
    let text = b.primitive(exact_plan::TypeKind::String);
    let op = b.source("provider", &[text], text);
    b.module(op, ("bridge", "local/m"), "send", true, false, "", "", "");
    b.source("run", &[text], text);
    let src = r#"
        let resolve, before, token;
        export function run(tag) {
            token=tag;
            __exact_turn_host('local/m#send',JSON.stringify(tag));
            return new Promise(ok=>{resolve=ok;});
        }
        export function __exactLocalPump() {
            const s=__exact_turn_host('poll','');
            if(!s)return false;
            if(!before) {
                before=s;
                __exact_turn_host('local/m#send',JSON.stringify(token+'2'));
            } else {
                resolve(token+'|'+before+'|'+s);
            }
            return true;
        }
    "#;
    let code = exact_js_ibex_compile::compile_module("paired.js", src)
        .unwrap()
        .bytes;
    let vm = IbexAppCarrier::from_plan(b.finish().unwrap(), code, crate::EngineConfig::default())
        .unwrap();
    let mut owner = Owner::new(&vm);
    let mut live = std::collections::BTreeMap::new();
    for (ticket, tag) in [(0, "A"), (44, "B"), (81, "C")] {
        let args = Value::list(vec![Value::str(tag)]).to_bytes();
        live.insert(ticket, owner.start(ticket, &args));
    }
    let mut log = Vec::new();
    let mut cases = std::fs::File::create(std::env::var("IBX_LOCAL_CALLS").unwrap()).unwrap();
    for (index, (ticket, tag, result)) in [
        (44, "B", Some(Err("denied".to_owned()))),
        (0, "A", Some(Ok(Value::str("one").to_bytes()))),
        (81, "C", None),
        (0, "A2", Some(Err("second".to_owned()))),
        (44, "B2", Some(Ok(Value::str("two").to_bytes()))),
    ]
    .into_iter()
    .enumerate()
    {
        let job = live.get_mut(&ticket).unwrap();
        let req = owner.dispatch(job);
        assert_eq!(req.package, "local/m");
        assert_eq!(req.operation, "send");
        assert_eq!(req.args, Value::list(vec![Value::str(tag)]).to_bytes());
        let id = req.id;
        writeln!(log, "{ticket} {req:?}").unwrap();
        let kind = match result {
            None => 0,
            Some(Ok(_)) => 2,
            Some(Err(_)) => 3,
        };
        writeln!(cases,"@export_abi\npub fn test_ibx_paused_{index}() -> bool:\n\tfacets fuel\n\treturn ibx_roundtrip(ticket: {ticket},id: {id},kind: {kind})").unwrap();
        let mut job = live.remove(&ticket).unwrap();
        if !owner.complete(&mut job, ticket, id, result) {
            assert_eq!(ticket, 81);
            writeln!(log, "{ticket} retired").unwrap();
            continue;
        }
        match owner.reply(&mut job) {
            None => {
                assert_eq!(id, 1);
                live.insert(ticket, job);
            }
            Some(Reply::Called(Ok(bytes))) => {
                assert_eq!(id, 2);
                let v = Value::from_bytes(&bytes).unwrap();
                assert_eq!(
                    v.text(),
                    if ticket == 0 {
                        "A|1:+\"one\"|2:-second"
                    } else {
                        "B|1:-denied|2:+\"two\""
                    }
                );
                writeln!(log, "{ticket} {}", v.text()).unwrap();
            }
            other => panic!("wrong reply {other:?}"),
        }
    }
    assert!(live.is_empty());
    std::fs::write(std::env::var("IBX_PAUSED_TRACE").unwrap(), log).unwrap();
}
