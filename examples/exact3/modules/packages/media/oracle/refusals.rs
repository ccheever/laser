// Run unchanged against the reference and against the K adapter in the
// checked dev profile. Compare both panic text and ordinary results.
use exact_module_doubles::{L1Reducer, ReducerInput, StepEnv};
use exact_module_schema::Target;
use exact_pkg_media::MediaReducer;
use serde_json::{json, Value};
use std::panic;

fn probe(op: &str, session: Value, payload: Value) -> Value {
    let mut state = MediaReducer.initial_state();
    state.session = session.clone();
    let input = match op {
        "pcmTap" => ReducerInput::StreamTick {
            stream_name: op.into(),
        },
        "startAudioRecording" | "stopAudioRecording" => ReducerInput::Call {
            request_id: 1,
            operation: op.into(),
            args: Default::default(),
        },
        _ => ReducerInput::Stimulus {
            kind: op.into(),
            payload: payload.clone(),
        },
    };
    let env = StepEnv {
        now_ms: 1,
        target: Target::Ios,
        provider: "default".into(),
        grants: Default::default(),
        binding: exact_module_door::Binding::Double,
    };
    let before = state.clone();
    let result = panic::catch_unwind(|| MediaReducer.step(&state, &input, &env));
    assert_eq!(before, state, "input changed during step");
    match result {
        Ok((next, effects)) => json!([op, session, payload, next.session, effects]),
        Err(err) => {
            let text = err
                .downcast_ref::<String>()
                .map(String::as_str)
                .or_else(|| err.downcast_ref::<&str>().copied())
                .expect("panic payload");
            json!([op,session,payload,{"panic":text}])
        }
    }
}
fn main() {
    panic::set_hook(Box::new(|_| {}));
    let mut rows = Vec::new();
    for s in [
        json!(null),
        json!(false),
        json!(7),
        json!("text"),
        json!([]),
        json!({}),
    ] {
        for op in [
            "startAudioRecording",
            "stopAudioRecording",
            "recordedBoxes",
            "configurePcmRing",
            "pcmChunk",
            "pcmTap",
        ] {
            rows.push(probe(op, s.clone(), json!({"capacity":1})));
        }
        rows.push(probe("configurePcmRing", s, json!({"capacity":-1})));
    }
    for seq in [u64::MAX - 1, u64::MAX] {
        rows.push(probe(
            "pcmChunk",
            json!({"nextProducerSeq":seq}),
            Value::Null,
        ));
        rows.push(probe(
            "pcmTap",
            json!({"nextDeliverySeq":seq,"pendingGap":{}}),
            Value::Null,
        ));
        rows.push(probe(
            "pcmTap",
            json!({"nextDeliverySeq":seq,"pcmRing":[{"chunk":[0,1,2,3,4]}]}),
            Value::Null,
        ));
    }
    for gap in [
        json!({"first":3,"last":2}),
        json!({"first":0,"last":u64::MAX}),
        json!(false),
    ] {
        rows.push(probe("pcmTap", json!({"pendingGap":gap}), Value::Null));
        rows.push(probe(
            "pcmChunk",
            json!({"pcmCapacity":1,"pcmRing":[0],"pendingGap":gap}),
            Value::Null,
        ));
    }
    println!("{}", json!(rows));
}
