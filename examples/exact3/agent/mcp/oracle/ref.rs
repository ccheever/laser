use exact_agent_mcp::DevPreflightSession;
use serde_json::{json, Value};

fn main() {
    let mut session = DevPreflightSession::new(".").unwrap();
    session.handle_line(r#"{"jsonrpc":"2.0","id":2,"method":"initialize","params":{}}"#);
    // dev_preflight.rs, requires_initialize_before_notifications_initialized_and_rejects_huge_u64
    let mut inputs = vec![
        4294967297,
        4294967807,
        0,
        1,
        127,
        128,
        129,
        255,
        256,
        257,
        8192,
        32767,
        32768,
        32769,
        u64::MAX,
    ];
    let mut seed = 1216u64;
    for _ in 0..16 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        inputs.push(seed % 40000);
        inputs.push(seed % 200);
    }
    for n in inputs {
        for listing in [true, false] {
            let (name, arguments) = if listing {
                ("list_contract_files", json!({"limit":n}))
            } else {
                (
                    "check_source",
                    json!({"path":"app.contract","source":"component A\n  view\n    text \"x\"\n","max_bytes":n}),
                )
            };
            let req = json!({"jsonrpc":"2.0","id":if listing {3} else {4},"method":"tools/call",
                           "params":{"name":name,"arguments":arguments}});
            let raw = session.handle_line(&req.to_string()).unwrap();
            let reply: Value = serde_json::from_str(&raw).unwrap();
            let accepted = if reply.get("error").is_some() {
                assert_eq!(reply["error"]["code"], -32602);
                0
            } else {
                assert_eq!(reply["result"]["isError"], false);
                n
            };
            println!("{listing} {n} {accepted}");
        }
    }
}
