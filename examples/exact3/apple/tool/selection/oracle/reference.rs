// The application library is unmodified. Compile the private field functions
// by path, with their original public literal_string method in scope.
use exact_apple_tool::selection::{self, literal_string};
#[path = "../src/selection/fields.rs"]
mod fields;
use exact_plan::{BindingKind, EventKind, Plan};
use exact_schema::NodeType;
use serde_json::json;
use std::fmt::Write;

fn hex(bytes: &[u8]) -> String {
    let mut out = String::new();
    for byte in bytes {
        write!(out, "{byte:02x}").unwrap();
    }
    out
}

fn record(name: &str, p: &Plan) {
    let mut nodes = Vec::new();
    for n in p.nodes.iter() {
        nodes.push(n.node_type);
        for v in [n.parent.map(|i| i.0).unwrap_or(u32::MAX), n.arm.map(|i| i.0).unwrap_or(u32::MAX),
                  n.order, n.bindings.start, n.bindings.len, n.handlers.start, n.handlers.len,
                  n.surface.map(|i| i.0).unwrap_or(u32::MAX)] {
            nodes.extend(v.to_le_bytes());
        }
    }
    let mut bindings = Vec::new();
    for b in p.bindings.iter() {
        bindings.push(b.kind as u8);
        bindings.extend(b.id.to_le_bytes());
        bindings.extend(b.expr.offset.to_le_bytes());
        bindings.extend(b.expr.len.to_le_bytes());
        bindings.push(u8::from(b.written));
    }
    let events = p.handlers.iter().map(|h| h.event as u8).collect::<Vec<_>>();
    let checks = [EventKind::Input, EventKind::Submit, EventKind::Change, EventKind::Key];
    let handles = checks.map(|event| (event as u8, fields::field_handles(p, event)));
    println!("{}", json!({
        "case":name, "nodes":hex(&nodes), "bindings":hex(&bindings), "events":hex(&events),
        "timers":p.timers.len(), "required":selection::required_inputs(p),
        "reports":selection::reports(p), "handles":handles,
        "submit":fields::field_submit(p), "completion":fields::field_completion(p),
        "field_edges":fields::field_insets(p), "text_edges":fields::content_insets(p, NodeType::Text)
    }));
}

fn main() {
    let (bound, submitted, pad_without_handler, pad_with_handler, no_fields) = include!("at_inputs.in");
    for (name, plan) in [("bound", &bound), ("submitted", &submitted), ("pad", &pad_without_handler),
                         ("pad-submit", &pad_with_handler), ("no-fields", &no_fields)] {
        record(name, plan);
    }
    for app in ["hello", "apple-images", "apple-navigation", "apple-list", "notes", "apple-fields"] {
        let path = exact_apple_tool::root().join(format!("apps/{app}/app.contract"));
        record(app, &contract::compile_path(&path).unwrap());
    }
    let mut sample = bound.clone();
    let node = sample.nodes.iter().find(|n| n.node_type == NodeType::TextInput as u8).unwrap();
    let mut field = node;
    field.handlers.start = 0;
    field.handlers.len = 1;
    field.bindings.start = 0;
    field.bindings.len = 1;
    *sample.nodes.to_mut() = vec![field];
    sample.bindings.to_mut().truncate(1);
    sample.handlers.truncate(1);
    for kind in [NodeType::TextInput, NodeType::Text] {
        sample.nodes.to_mut()[0].node_type = kind as u8;
        for id in [5, 6, 7, 8, 9, 10, 42, 43, 44, 45, 46, 47, 262] {
            let b = &mut sample.bindings.to_mut()[0];
            b.kind = BindingKind::Style;
            b.id = id;
            record(&format!("edge-{kind:?}-{id}"), &sample);
        }
    }
    sample.bindings.to_mut()[0].id = 6;
    sample.bindings.to_mut()[0].kind = BindingKind::Prop;
    sample.nodes.to_mut()[0] = field;
    for event in [EventKind::Input, EventKind::Change, EventKind::Scroll, EventKind::Scrollend, EventKind::Key] {
        sample.handlers[0].event = event;
        record(&format!("event-{}", event as u8), &sample);
    }
    sample.handlers[0].event = EventKind::Input;
    sample.handlers.push(exact_plan::HandlersRow { event: EventKind::Change, ..sample.handlers[0].clone() });
    sample.nodes.to_mut().push(exact_plan::NodesRow { handlers: exact_plan::HandlersRange { start: 1, len: 1 }, ..field });
    record("separate-input-change", &sample);
    sample.nodes.to_mut()[1].handlers = exact_plan::HandlersRange { start: 0, len: 2 };
    record("same-input-change", &sample);
    sample.handlers.swap(0, 1);
    record("reverse-input-change", &sample);
    for kind in [NodeType::ScrollView, NodeType::List, NodeType::Canvas] {
        sample.nodes.to_mut()[1].node_type = kind as u8;
        record(&format!("late-{kind:?}"), &sample);
    }
    sample.nodes.to_mut().clear();
    sample.bindings.to_mut().clear();
    sample.handlers.clear();
    record("empty", &sample);
    let expr = bound.bindings.get(0).unwrap().expr;
    sample.timers.push(exact_plan::TimersRow {
        change:false, wait:0, max_ms:0, tolerance_ms:0, interval_ms:1,
        action:exact_plan::ActionsId(0), once:true, frame:false, name:exact_plan::StrId(0),
        gated:false, gate:expr, keyed:false, key:expr,
    });
    record("timer-only", &sample);
}
