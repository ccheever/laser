// Cargo example in a disposable copy. The two hook modules are private, so
// include their exact sources alongside the unmodified public library.
#[path = "../src/build/gesture_hooks.rs"]
mod gesture_hooks;

use exact_apple_tool::build::CapturedInputs;
use exact_plan::{EventKind, Plan};
use serde_json::json;

fn pan_plans() -> [Plan; 2] {
    let tests = include_str!("../src/build/pan_tests.rs");
    let mut sources = tests.split("contract::compile(").skip(1);
    let first = sources.next().unwrap().split_once(").unwrap()").unwrap().0;
    let second = sources.next().unwrap().split_once("r#\"").unwrap().1;
    assert!(sources.next().is_none());
    let text: String = serde_json::from_str(first).unwrap();
    let pan = contract::compile(&text).unwrap();
    assert!(CapturedInputs::for_plan(&pan, false, false, false, false).unwrap().shown);
    let double = contract::compile(second.split_once("\"#").unwrap().0).unwrap();
    [pan, double]
}

fn events(plan: &Plan) -> Vec<u8> {
    plan.handlers.iter().map(|h| h.event as u8).collect()
}

fn record_plan(name: &str, plan: &Plan) {
    println!("{}", json!({
        "case": name, "events": events(plan),
        "commit": gesture_hooks::plan_uses_gesture_commits(plan)
    }));
}

fn main() {
    let [mut plan, double] = pan_plans();
    record_plan("pan", &plan);
    record_plan("moving-box", &double);
    let row = plan.handlers[0].clone();
    for e in EventKind::ALL {
        println!("{}", json!({"event": e as u8, "commit": gesture_hooks::is_gesture_commit(e)}));
        plan.handlers = vec![exact_plan::HandlersRow { event: e, ..row.clone() }];
        record_plan("singleton", &plan);
    }
    plan.handlers.clear();
    record_plan("empty", &plan);
    let mut seed = 0xdec1_5015u32;
    for n in 1..=32 {
        plan.handlers.clear();
        for _ in 0..n {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let event = EventKind::ALL[(seed as usize) % EventKind::ALL.len()];
            plan.handlers.push(exact_plan::HandlersRow { event, ..row.clone() });
        }
        record_plan("seeded", &plan);
    }
}
