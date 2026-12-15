// Exercise refusals beyond the pinned integration suites through both public APIs.
use exact_agent_mcp::*;
use exact_operation::{
    form::{Builder, Checked, Fields, Instruction, Type},
    EffectCeiling, Held, Reads, Value as Atom,
};
use serde_json::{json, Value};
use std::cell::Cell;

struct Host {
    fail: Cell<u32>,
}
impl<'a> Reads<'a> for &'a Host {
    type Row = u32;
    type Error = &'static str;
    fn key(&self, _: u16, _: &[Atom<'a>]) -> Result<Held<Option<u32>>, Self::Error> {
        match self.fail.get() {
            1 | 5 => Err("no snapshot"),
            2 => Ok(Held::NotHeld),
            3 => Ok(Held::Yes(None)),
            _ => Ok(Held::Yes(Some(0))),
        }
    }
    fn field(&self, _: u32, _: u32) -> Option<Atom<'a>> {
        Some(Atom::Text("before"))
    }
}
impl OperationHost for Host {
    type Row = u32;
    type ReadError = &'static str;
    type Snapshot<'a> = &'a Host;
    fn snapshot(&self) -> Self::Snapshot<'_> {
        self
    }
    fn approve(&self, _: &ApprovalRequest<'_>) -> Result<(), String> {
        if self.fail.get() == 4 {
            self.fail.set(5)
        }
        Ok(())
    }
    fn commit(&mut self, _: &str, _: &[CommittedChange]) -> Result<(), String> {
        Err("write refused".into())
    }
    fn query(&self, r: &QueryRequest<'_>) -> Result<QueryPage, String> {
        let cursor = match r.cursor {
            Some("next") => {
                return Ok(QueryPage {
                    rows: vec![],
                    next_cursor: Some("\n".into()),
                })
            }
            Some("row") => Some("".into()),
            Some("empty") => {
                return Ok(QueryPage {
                    rows: vec![],
                    next_cursor: Some("z".repeat(1024)),
                })
            }
            _ => return Err("query refused".into()),
        };
        Ok(QueryPage {
            rows: vec![QueryRow {
                collection: 0,
                key: vec![],
                fields: vec![],
                cursor,
            }],
            next_cursor: None,
        })
    }
}
fn tool(s: &mut McpSession<Host>, name: &str, arguments: Value) {
    let req = json!({"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":name,"arguments":arguments}});
    let response = s.handle_line(&req.to_string()).unwrap();
    serde_json::from_str::<Value>(&response).unwrap();
}
#[test]
fn extra_refusals() {
    let plan = contract::compile("component App\n  view\n    text \"x\"\n").unwrap();
    let m = contract::agent_manifest::agent_manifest(&plan).unwrap();
    let mut s = McpSession::new(
        m,
        OwnedDelegationPolicy {
            ceiling: EffectCeiling::AllowBoundedWrites,
            allowed_collections: None,
            max_changed_rows: 2,
            max_changed_fields: 2,
        },
        "test",
        Host { fail: Cell::new(0) },
    );
    for req in [
        "null",
        "[]",
        r#"{"id":true}"#,
        r#"{"id":1}"#,
        r#"{"id":2,"jsonrpc":"2.0"}"#,
        r#"{"jsonrpc":"2.0","id":1,"method":"ping"}"#,
        r#"{"jsonrpc":"2.0","id":1,"method":"initialize"}"#,
    ] {
        s.handle_line(req).unwrap();
    }
    for params in [
        Value::Null,
        json!({}),
        json!({"name":"x"}),
        json!({"name":"x","arguments":false}),
    ] {
        s.handle_line(
            &json!({"id":2,"jsonrpc":"2.0","method":"tools/call","params":params}).to_string(),
        )
        .unwrap();
    }
    let mut b = Builder::new(&[Type::Text, Type::Text], 1);
    for i in [
        Instruction::Param(0),
        Instruction::Key {
            collection: 0,
            arity: 1,
            slot: 0,
            absent: 0,
        },
        Instruction::Param(1),
        Instruction::Set {
            collection: 0,
            slot: 0,
            fields: Fields::new(&[0]),
        },
    ] {
        b.push(i).unwrap();
    }
    s.register_operation(RegisteredOperation {
        name: "edit".into(),
        description: "write".into(),
        param_names: vec!["z".into(), "a".into()],
        refusal_codes: vec![],
        form: Checked::new(b.finish().unwrap()).unwrap(),
        handoff_route: Some("/x/:z".into()),
    })
    .unwrap();
    s.register_query(RegisteredQuery {
        name: "q".into(),
        description: "fields".into(),
        read_collections: vec![2, 0, 2],
        params: vec![("n".into(), Type::Int), ("b".into(), Type::Bool)],
    })
    .unwrap();
    for args in [
        json!({}),
        json!({"scope":"overview","zzz":1}),
        json!({"scope":"operation"}),
        json!({"scope":"shapes","name":"x"}),
        json!({"scope":"operations","name":"edit"}),
        json!({"scope":"queries","name":"q"}),
        json!({"scope":"queries","offset":999}),
        json!({"scope":"queries","max_bytes":0}),
        json!({"scope":"routes","name":"x"}),
        json!({"scope":"routes","offset":-1}),
        json!({"scope":"routes","max_bytes":null}),
        json!({"scope":"operations","name":false}),
    ] {
        tool(&mut s, "describe", args)
    }
    for cursor in [
        json!(null),
        json!(42),
        json!(""),
        json!("\u{7f}"),
        json!("a".repeat(1025)),
        json!("row"),
        json!("next"),
        json!("empty"),
    ] {
        tool(
            &mut s,
            "query",
            json!({"query":"q","args":{"n":i64::MIN,"b":true},"max_bytes":256,"cursor":cursor}),
        );
    }
    for args in [
        json!({"query":"none","args":{}}),
        json!({"query":"q","args":{"n":0,"b":0}}),
        json!({"query":"q","args":{"n":u64::MAX}}),
        json!({"query":"q","args":{"n":1,"b":false,"z":0}}),
        json!({"query":"q","args":{}}),
    ] {
        tool(&mut s, "query", args)
    }
    for name in ["invoke", "dry_run"] {
        for args in [
            json!({}),
            json!({"operation":"edit"}),
            json!({"operation":"missing","args":{}}),
            json!({"operation":"edit","args":{"a":"x","z":0}}),
            json!({"operation":"edit","args":{},"receipt":42}),
        ] {
            tool(&mut s, name, args)
        }
    }
    for candidates in [
        json!(null),
        json!([false]),
        json!([{}]),
        json!([{"operation":"x"}]),
        json!([{"operation":"x","args":{}},{"operation":"edit","args":{}}]),
        json!(vec![0; 33]),
    ] {
        tool(&mut s, "probe", json!({"candidates":candidates}))
    }
    for mode in 0..5 {
        s.host().fail.set(mode);
        let a = json!({"operation":"edit","args":{"a":"after","z":"π.a/%"}});
        tool(&mut s, "probe", json!({"candidates":[a]}));
        tool(&mut s, "dry_run", a.clone());
        tool(&mut s, "invoke", a);
    }
    s.host().fail.set(0);
    for (rows, fields) in [(0, 1), (1, 0)] {
        s.set_session_budget(SessionBudget {
            max_total_changed_rows: rows,
            max_total_changed_fields: fields,
            ..Default::default()
        });
        tool(
            &mut s,
            "invoke",
            json!({"operation":"edit","args":{"a":"after","z":"1"}}),
        );
    }
}
