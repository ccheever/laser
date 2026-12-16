// Run this same example against both the unmodified crate and the K overlay.
use exact_module_door::Binding;
use exact_module_doubles::{L1Reducer, ReducerEffect, ReducerInput, StepEnv};
use exact_module_schema::Target;
use exact_pkg_local_server::LocalServerReducer;
use serde_json::json;

fn main() {
    let env = StepEnv {
        now_ms: 0,
        target: Target::Ios,
        provider: "default".into(),
        grants: Default::default(),
        binding: Binding::Double,
    };
    let max = u64::MAX;
    for (host, id, port) in [
        ("localhost", max - 40000, 0),
        ("localhost", max - 39999, 0),
        ("localhost", max, 0),
        ("localhost", max - 1, max),
        ("localhost", max, 1),
        ("bad", max, 0),
    ] {
        let mut state = LocalServerReducer.initial_state();
        state.session["nextId"] = json!(id);
        let input = ReducerInput::Call {
            request_id: 10,
            operation: "bindLoopback".into(),
            args: std::collections::BTreeMap::from([
                ("host".into(), json!(host)),
                ("port".into(), json!(port)),
            ]),
        };
        let before=(state.session.clone(), state.durable.clone());
        let (tag, family, assigned, next) =
            match std::panic::catch_unwind(|| LocalServerReducer.step(&state, &input, &env)) {
                Err(panic) => {
                    assert_eq!(
                        panic.downcast_ref::<&str>(),
                        Some(&"attempt to add with overflow")
                    );
                    (if port == 0 { 4 } else { 5 }, 0, 0, id)
                }
                Ok((next, effects)) => {
                    let [ReducerEffect::Reply {
                        request_id: 10,
                        result,
                    }] = effects.as_slice()
                    else {
                        panic!()
                    };
                    let value = next.session["nextId"].as_u64().unwrap();
                    match result {
                        Ok(reply) => {
                            assert_eq!(reply["listenerId"], id);
                            assert_eq!(next.session["listeners"][id.to_string()], reply["address"]);
                            let close = ReducerInput::Call {
                                request_id: 11,
                                operation: "closeListener".into(),
                                args: std::collections::BTreeMap::from([("listenerId".into(), json!(id))]),
                            };
                            let (closed, replies) = LocalServerReducer.step(&next, &close, &env);
                            assert!(closed.session["listeners"].get(id.to_string()).is_none());
                            assert!(matches!(replies.as_slice(),
                                [ReducerEffect::Reply { request_id: 11, result: Ok(v) }] if v == true));
                            let addr: std::net::SocketAddr = reply["address"]
                                .as_str()
                                .unwrap()
                                .strip_prefix("http://")
                                .unwrap()
                                .parse()
                                .unwrap();
                            assert!(addr.is_ipv4());
                            (1, 4, addr.port(), value)
                        }
                        Err(error) => {
                            assert_eq!(error, "NON_LOOPBACK_REFUSED");
                            (3, 0, 0, value)
                        }
                    }
                }
            };
        assert_eq!((state.session, state.durable), before);
        println!("ls_check_reducer(host: b\"{host}\", id: {id}, port: {port}, tag: {tag}, family: {family}, assigned: {assigned}, next: {next})");
    }
}
