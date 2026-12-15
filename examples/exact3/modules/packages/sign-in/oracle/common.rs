use exact_module_doubles::{L1Reducer, ReducerInput, ReducerState, StepEnv};
use exact_module_schema::Target;
use serde_json::json;
fn declarations() {
    let value = serde_json::to_string(&schema()).unwrap();
    let len = value.len();
    println!("pub fn test_schema() -> bool:\n\tvar dst: FixedArray[u8, {len}]=fixed_new()\n\tif si_schema(edit dst: dst.as_mut_slice())!={len}: return false\n\treturn base_compare(a: dst.as_slice(), b: b{value:?})==0");
    let init = serde_json::to_string(&SignInReducer.initial_state()).unwrap();
    let len = init.len();
    println!("pub fn test_initial() -> bool:\n\tvar dst: FixedArray[u8, {len}]=fixed_new()\n\tif si_initial(edit dst: dst.as_mut_slice())!={len}: return false\n\treturn base_compare(a: dst.as_slice(), b: b{init:?})==0");
}
fn step(
    label: &str,
    state: &ReducerState,
    tag: u32,
    name: &str,
    now: u64,
    target: Target,
    payload: serde_json::Value,
) -> ReducerState {
    let input = match tag {
        1 => ReducerInput::Call {
            request_id: now,
            operation: name.into(),
            args: Default::default(),
        },
        2 => ReducerInput::Stimulus {
            kind: name.into(),
            payload: payload.clone(),
        },
        3 => ReducerInput::StreamTick {
            stream_name: name.into(),
        },
        _ => ReducerInput::Cancel { request_id: now },
    };
    let env = StepEnv {
        now_ms: now,
        target,
        provider: "default".into(),
        grants: Default::default(),
        binding: exact_module_door::Binding::Double,
    };
    let (next, effects) = SignInReducer.step(state, &input, &env);
    assert_eq!(state.durable, next.durable);
    let answer = serde_json::to_string(&(&next.session, &effects)).unwrap();
    let len = answer.len();
    let (session, durable, data) = (
        state.session.to_string(),
        state.durable.to_string(),
        payload.to_string(),
    );
    let os = target.as_str();
    println!("pub fn test_{label}() -> bool:\n\tvar dst: FixedArray[u8, {len}]=fixed_new()\n\tif si_step(tag: {tag}, name: b{name:?}, id: {now}, now: {now}, target: b{os:?}, session: b{session:?}, durable: b{durable:?}, payload: b{data:?}, edit dst: dst.as_mut_slice())!={len}: return false\n\treturn base_compare(a: dst.as_slice(), b: b{answer:?})==0");
    next
}
fn reducers() {
    declarations();
    let init = SignInReducer.initial_state();
    step(
        "unrecognized",
        &init,
        1,
        "other",
        35,
        Target::Linux,
        json!(null),
    );
    step("cancel", &init, 0, "", 10, Target::Ios, json!(null));
    step(
        "signInWithApple",
        &init,
        1,
        "signInWithApple",
        1,
        Target::Ios,
        json!(null),
    );
    step(
        "getAppleCredentialState",
        &init,
        1,
        "getAppleCredentialState",
        1,
        Target::Ios,
        json!(null),
    );
    step(
        "signInWithGoogle",
        &init,
        1,
        "signInWithGoogle",
        1,
        Target::Ios,
        json!(null),
    );
}
