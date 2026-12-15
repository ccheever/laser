use exact_module_door::Binding;
use exact_module_doubles::{L1Reducer, ReducerInput, StepEnv};
use exact_module_schema::Target;
use exact_pkg_background::BackgroundReducer;
use serde_json::{json, Value};

pub fn vectors() {
    let env = StepEnv {
        now_ms: 0,
        target: Target::Ios,
        provider: "default".into(),
        grants: Default::default(),
        binding: Binding::Double,
    };
    let r = BackgroundReducer;
    let task = |operation: &str| ReducerInput::Call {
        request_id: 42,
        operation: operation.into(),
        args: serde_json::from_value(json!({"taskId":"abc","transferId":"same"})).unwrap(),
    };
    let result = |ok| ReducerInput::DurableResult {
        durable_op_id: 42,
        idempotency_key: "transfer:same".into(),
        ok,
        payload: Value::Null,
    };
    let hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    for (session, durable, event) in [
        (json!({}), json!(false), task("registerSync")),
        (json!({}), json!({"syncTasks":[]}), task("registerSync")),
        (json!({}), json!(42), task("unregisterSync")),
        (json!(1), json!({}), task("enqueueTransfer")),
        (
            json!({"inFlightTransfers":"x"}),
            json!({}),
            task("enqueueTransfer"),
        ),
        (json!(false), json!(42), result(true)),
        (json!([]), json!(false), result(false)),
        (json!({}), json!("text"), result(true)),
        (json!({}), json!({"completedTransfers":1}), result(true)),
        (json!(null), json!(null), task("registerSync")),
        (json!(null), json!(null), task("unregisterSync")),
        (
            json!({}),
            json!({"syncTasks":false}),
            task("unregisterSync"),
        ),
        (json!(null), json!(null), task("enqueueTransfer")),
        (
            json!({"inFlightTransfers":false}),
            json!(null),
            result(true),
        ),
        (json!(null), json!(false), result(false)),
        (json!([]), json!(false), task("noop")),
        (json!(false), json!({}), task("registerSync")),
        (json!([]), json!(false), task("unregisterSync")),
    ] {
        let mut state = r.initial_state();
        state.session = session;
        state.durable = durable;
        match std::panic::catch_unwind(|| r.step(&state, &event, &env)) {
            Ok(out) => println!("{}", json!(["step", [state, event], out])),
            Err(err) => {
                let reason = err.downcast_ref::<String>().unwrap();
                let (key, kind) = reason
                    .strip_prefix("cannot access key ")
                    .unwrap()
                    .rsplit_once(" in JSON ")
                    .unwrap();
                let key: String = serde_json::from_str(key).unwrap();
                println!("{}", json!(["step",[state,event],{"panic":[key,kind]}]));
            }
        }
    }
    std::panic::set_hook(hook);
}
