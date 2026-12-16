#![allow(dead_code)]
use contract::agent_manifest::{
    self as reference, AgentManifest, RouteEntry, ShapeEntry, ToolAnnotations, ToolEntry,
};
use exact_plan::Plan;
use serde_json::{Value, json};
use std::hint::black_box;
use std::time::Instant;

extern crate self as cli_k;
include!("link.rs");
mod agent_transport;
#[path = "adapted.rs"]
mod faces_adapter;
mod inputs;
mod adapter {
    use super::{AgentManifest, RouteEntry, ShapeEntry, ToolAnnotations, ToolEntry, Value};
    include!("project.rs");
    include!("build.rs");
}
fn record(_: &Plan, _: usize, _: &Value) {}

fn fixture() -> (Plan, Value) {
    let mut plan = contract::compile(inputs::APP_SOURCE).unwrap();
    plan.app_id = "com.example.notes".into();
    let face = json!({"title":"Count Notes","doors":["web","apple","android"]});
    for i in 0..plan.tools.len() {
        let mut entry = face.clone();
        entry["digest"] = contract::faces::face_digest(&plan, i, &face).into();
        plan.set_tool_face(i, &entry.to_string());
    }
    (plan, face)
}
fn measure<T>(f: &impl Fn() -> T, repetitions: usize) -> u128 {
    let start = Instant::now();
    for _ in 0..repetitions {
        drop(black_box(f()));
    }
    start.elapsed().as_nanos()
}
fn pair<T: std::fmt::Debug + PartialEq>(
    label: &str,
    repetitions: usize,
    rust: impl Fn() -> T,
    k: impl Fn() -> T,
) {
    if let Some(name) = std::env::args().nth(1) {
        if name == label {
            match std::env::args().nth(2).unwrap().as_str() {
                "rust" => measure(&rust, repetitions),
                "k" => measure(&k, repetitions),
                _ => unreachable!(),
            };
        }
        return;
    }
    assert_eq!(rust(), k(), "{label}");
    measure(&rust, 5);
    measure(&k, 5);
    for i in 0..21 {
        let (r, t) = if i % 2 == 0 {
            (measure(&rust, repetitions), measure(&k, repetitions))
        } else {
            let t = measure(&k, repetitions);
            (measure(&rust, repetitions), t)
        };
        let control = measure(&rust, repetitions);
        println!("{label}\t{i}\t{repetitions}\t{r}\t{t}\t{control}");
    }
}
fn main() {
    let (p, face) = fixture();
    let m = reference::agent_manifest(&p).unwrap();
    pair(
        "face",
        400,
        || contract::faces::face_digest(black_box(&p), 0, black_box(&face)),
        || faces_adapter::face_digest(black_box(&p), 0, black_box(&face)),
    );
    pair(
        "manifest",
        40,
        || reference::agent_manifest(black_box(&p)),
        || adapter::agent_manifest(black_box(&p)),
    );
    pair(
        "web",
        40,
        || reference::public_web_manifest(black_box(&m)),
        || adapter::public_web_manifest(black_box(&m)),
    );
    pair(
        "integrated",
        40,
        || reference::public_web_manifest(&reference::agent_manifest(black_box(&p)).unwrap()),
        || adapter::public_web_manifest(&adapter::agent_manifest(black_box(&p)).unwrap()),
    );
}
