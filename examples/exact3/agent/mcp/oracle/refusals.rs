// Differential probes with competing faults. Stop before any workspace read,
// query or approval. The sole ready state is an initialized empty catalog.
#![allow(dead_code, unused_imports)]
include!("extra.rs");

fn main() {
    let plan = contract::compile("component App\n  view\n    text \"x\"\n").unwrap();
    let manifest = contract::agent_manifest::agent_manifest(&plan).unwrap();
    let mut normal = McpSession::new(
        manifest,
        OwnedDelegationPolicy {
            ceiling: EffectCeiling::AllowBoundedWrites,
            allowed_collections: None,
            max_changed_rows: 2,
            max_changed_fields: 2,
        },
        "test",
        Host { fail: Cell::new(0) },
    );
    let mut dev = DevPreflightSession::new(".").unwrap();
    let init = r#"{"jsonrpc":"2.0","id":1,"method":"initialize"}"#;
    normal.handle_line(init).unwrap();
    dev.handle_line(init).unwrap();
    let mut call = |development: bool, name: &str, arguments: Value| {
        let request = json!({"jsonrpc":"2.0","id":2,"method":"tools/call",
                             "params":{"name":name,"arguments":arguments}});
        let line = request.to_string();
        let reply = if development { dev.handle_line(&line) } else { normal.handle_line(&line) }.unwrap();
        println!("{}", json!([development, request, reply]));
    };
    for args in [
        json!({"bad":1,"path":false,"source":false}),
        json!({"path":false,"source":false,"max_bytes":0}),
        json!({"path":"a","source":false,"max_bytes":0}),
        json!({"path":"a","source":"π".repeat(8193),"max_bytes":0}),
        json!({"path":"a","source":"π".repeat(8192),"max_bytes":0}),
    ] { call(true, "check_source", args); }
    for n in [json!(null),json!(false),json!("1"),json!(-1),json!(1.5),json!(0),
              json!(129),json!(4294967297u64),json!(u64::MAX)] {
        call(true, "list_contract_files", json!({"limit":n}));
    }
    for n in [json!(null),json!(false),json!(-1),json!(1.5),json!(0),json!(255),
              json!(32769),json!(4294967552u64),json!(u64::MAX)] {
        call(true, "check", json!({"max_bytes":n}));
    }
    call(true, "check", json!({"path":false,"max_bytes":false}));
    call(true, "list_contract_files", json!({"subdir":false,"limit":false}));
    call(true, "list_contract_files", json!({"bad":1,"subdir":false}));
    call(true, "unknown", json!({}));
    for args in [
        json!({"extra":true,"name":false}),
        json!({"name":false,"offset":-1}),
        json!({"scope":"unknown","name":false,"offset":-1}),
        json!({"scope":"unknown","offset":-1,"max_bytes":false}),
        json!({"scope":"unknown","max_bytes":false}),
        json!({"scope":"unknown"}),
        json!({"scope":"operation"}),
        json!({"scope":"operation","name":"x"}),
        json!({"scope":"queries","offset":u64::MAX}),
        json!({"scope":"operations","name":null,"max_bytes":u64::MAX}),
    ] { call(false, "describe", args); }
    for args in [
        json!({"extra":1}),json!({}),json!({"query":"q","cursor":false}),
        json!({"query":"q","args":{},"cursor":false,"max_bytes":-1}),
        json!({"query":"q","args":{},"cursor":"","max_bytes":-1}),
        json!({"query":"q","args":{},"cursor":null,"max_bytes":-1}),
        json!({"query":"q","args":{},"cursor":"π".repeat(512),"max_bytes":0}),
        json!({"query":"q","args":{},"cursor":"π".repeat(512)+"x"}),
        json!({"query":"q","args":{},"cursor":"\u{7f}"}),
    ] { call(false, "query", args); }
    for name in ["invoke", "dry_run"] {
        for args in [json!({"extra":1}),json!({}),json!({"operation":"x"}),json!({"operation":"x","args":{}})] {
            call(false, name, args);
        }
    }
    for receipt in [json!(false),json!("1".repeat(63)),json!("a".repeat(64)),json!("0".repeat(65)),json!("z".repeat(64))] {
        call(false, "invoke", json!({"operation":"x","args":{},"receipt":receipt}));
    }
    for args in [json!({"extra":0}),json!({}),json!({"candidates":false}),
                 json!({"candidates":[false]}),json!({"candidates":[{"extra":0}]}),
                 json!({"candidates":[{}]}),json!({"candidates":[{"operation":"x"}]}),
                 json!({"candidates":vec![false;33]})] {
        call(false, "probe", args);
    }
}
