// Exercise two real Ibex requests on one capability. No device or
// TypeScript bundler is involved. Both providers use the scanner manifest.
use exact_android::{FixedMeasure, Session};
use exact_engine_api::{SafeAreaInsets, Viewport};
use exact_js_ibex_compile::compile_module;
use exact_plan::Value;
use std::path::Path;

#[test]
fn ah_simultaneous_requests() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/scanner/app.contract");
    let plan = contract::compile_path_source(
        &path,
        r#"
component App:
  resource greeting = lookup() as shape string else empty()
  view:
    text greeting
"#,
    )
    .unwrap();
    let module = compile_module(
        "app.js",
        r##"
const resolvers = {};
function read(provider) {
    return new Promise(resolve => {
        const key = __exact_turn_host("local/" + provider + "#read", '{"label":"Shop"}');
        resolvers[key] = resolve;
    });
}
export function __exactLocalPump() {
    const message = __exact_turn_host("poll", "");
    if (!message) return false;
    const split = message.indexOf(":");
    const id = message.slice(0, split);
    resolvers[id](JSON.parse(message.slice(split + 2)));
    delete resolvers[id];
    return true;
}
export async function lookup() {
    const pair = await Promise.all([read("counter"), read("other")]);
    return pair.join("-");
}
"##,
    )
    .unwrap();
    let mut session = Session::boot_with_kept_and_ibc(
        &plan.encode(),
        90,
        Viewport {
            width: 390.,
            height: 844.,
            font: 16.,
        },
        SafeAreaInsets::default(),
        FixedMeasure,
        None,
        Some(module.bytes),
    )
    .unwrap();
    assert!(session.take_and_acknowledge_delta().is_some());
    let mut calls = session.take_local_calls();
    let mut tickets = Vec::new();
    for package in ["local/counter", "local/other"] {
        let n = u32::from_le_bytes(calls[..4].try_into().unwrap()) as usize;
        let frame = &calls[4..4 + n];
        tickets.push(u64::from_le_bytes(frame[..8].try_into().unwrap()));
        assert_eq!(&frame[8..16], &[0; 8]);
        assert_eq!(&frame[20..20 + package.len()], package.as_bytes());
        calls.drain(..4 + n);
    }
    assert!(calls.is_empty());
    assert_ne!(tickets[0], tickets[1]);
    assert!(session.complete_local_call(tickets[1], Some(Value::str("two").to_bytes()), 1));
    assert!(!session.complete_local_call(tickets[1], None, 2));
    assert!(session.take_local_calls().is_empty());
    assert!(session.complete_local_call(tickets[0], Some(Value::str("one").to_bytes()), 3));
    assert!(session.take_and_acknowledge_delta().is_some());
    assert!(session
        .snapshot()
        .all_reading_order()
        .into_iter()
        .filter_map(|node| session.snapshot().row::<exact_scene::Text>(node))
        .any(|(_, t)| *t == "one-two"));
}
