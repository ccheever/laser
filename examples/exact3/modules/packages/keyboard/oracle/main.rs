use exact_module_doubles::*;
use exact_module_schema::Target;
use exact_pkg_keyboard::*;
fn main() {
    println!("{}", serde_json::to_string(&schema()).unwrap());
    let env = StepEnv {
        now_ms: 0,
        target: Target::Ios,
        provider: "default".into(),
        grants: Default::default(),
        binding: exact_module_door::Binding::Double,
    };
    let state = KeyboardReducer.initial_state();
    for name in ["dismiss", "keyboard-metrics", "", "Dismiss", "dismiss!"] {
        for (i, input) in [
            ReducerInput::Call {
                request_id: 1,
                operation: name.into(),
                args: Default::default(),
            },
            ReducerInput::Stimulus {
                kind: name.into(),
                payload: serde_json::Value::Null,
            },
        ]
        .iter()
        .enumerate()
        {
            let (_, eff) = KeyboardReducer.step(&state, input, &env);
            let tag = match &eff[..] {
                [] => 0,
                [ReducerEffect::Reply { .. }] => 1,
                [ReducerEffect::EmitStream { .. }] => 2,
                _ => panic!(),
            };
            println!("kb_reduce(kind: {},name: b{name:?})=={tag}", i + 1);
        }
    }
}
