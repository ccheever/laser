// The application library is unmodified. Compile the private field functions
// by path, with their original public literal_string method in scope.
use exact_apple_tool::selection::{self, literal_string};
#[path = "../src/selection/fields.rs"]
mod fields;
use exact_plan::{BindingKind, EventKind, Plan};
use exact_schema::NodeType;
use serde_json::json;
use std::fmt::Write;
#[path = "at_views.in"]
mod views;

fn hex(bytes: &[u8]) -> String {
    let mut out = String::new();
    for byte in bytes {
        write!(out, "{byte:02x}").unwrap();
    }
    out
}

fn record(name: &str, p: &Plan) {
    let views::Views { nodes, bindings, events, text, spans, derives } = views::project(p);
    let checks = [EventKind::Input, EventKind::Submit, EventKind::Change, EventKind::Key];
    let handles = checks.map(|event| (event as u8, fields::field_handles(p, event)));
    let literals = p.bindings.iter().map(|b| literal_string(p,b.expr).map(|v| hex(v.as_bytes()))).collect::<Vec<_>>();
    println!("{}", json!({
        "text":hex(&text), "spans":hex(&spans), "derives":derives, "code":hex(p.code.as_ref()),
        "policy":fields::field_policy(p), "secure":fields::secure_field_text(p),
        "textarea":fields::textarea(p), "growing":fields::growing_textarea(p), "literals":literals,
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
    let password = include!("at_password.in");
    record("password-app", &password);
    editor_cases(&bound);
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
    *sample.nodes.to_mut() = vec![field; 32];
    record("stride-32", &sample);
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


fn editor_cases(bound: &Plan) {
    use exact_plan::{Code, DerivesRow, Opcode, StrId, TypesId};
    let mut p = bound.clone();
    let mut field = p.nodes.iter().find(|n| n.node_type == NodeType::TextInput as u8).unwrap();
    let value = p.bindings.iter().find(|b| b.kind==BindingKind::Prop && b.id==17).unwrap();
    field.bindings = exact_plan::BindingsRange { start:0, len:2 };
    *p.nodes.to_mut() = vec![field];
    *p.bindings.to_mut() = vec![value, value];
    let mut expressions = Vec::new();
    for name in ["password", "PassWord", "password!", "passwords", "passw0rd", "textarea",
                 "TEXTAREA", "textfield", "content", "Content", "contenT", "auto", "", "é"] {
        let id = p.strings.len() as u32;
        p.strings.push(name);
        let mut code = vec![Opcode::Str as u8];
        code.extend(id.to_le_bytes());
        code.push(Opcode::Return as u8);
        expressions.push((name, code));
    }
    expressions.extend([("computed",vec![0,0,0,0,0,40]), ("non-return",vec![2,0,0,0,0,0]),
                        ("short",vec![2,0,0,0,40]), ("empty",vec![]), ("long",vec![2,0,0,0,0,0,40])]);
    for (name, raw) in expressions {
        let expr = Code { offset:p.code.len() as u32, len:raw.len() as u32 };
        p.code.to_mut().extend(raw);
        for (id, kind) in [(15,BindingKind::Prop), (33,BindingKind::Prop), (80,BindingKind::Style)] {
            p.bindings.to_mut()[1] = exact_plan::BindingsRow {kind,id,expr,..value};
            record(&format!("literal-{id}-{name}"), &p);
        }
        if name=="content" {
            p.bindings.to_mut()[1].kind = BindingKind::Prop;
            record("content-prop-not-style", &p);
            p.bindings.to_mut()[1].kind = BindingKind::Style;
            p.bindings.to_mut()[1].id = 79;
            record("content-wrong-style", &p);
        }
        if name=="password" {
            p.bindings.to_mut()[1].id=15;
            record("wrong-kind", &p);
            p.bindings.to_mut()[1].kind=BindingKind::Prop;
            p.nodes.to_mut()[0].node_type=NodeType::Text as u8;
            record("wrong-node", &p);
            p.nodes.to_mut().push(field);
            record("password-on-second-node", &p);
            p.nodes.to_mut().pop();
            p.nodes.to_mut()[0]=field;
            p.derives.clear();
            let mut last=expr;
            for depth in 1..=65 {
                let index = p.derives.len() as u32;
                p.derives.push(DerivesRow { name:StrId(0), ty:TypesId(0), body:last, owner:None, unsettled:true });
                last=Code { offset:p.code.len() as u32, len:6 };
                let code=p.code.to_mut();
                code.push(Opcode::LoadDerive as u8);
                code.extend(index.to_le_bytes());
                code.push(Opcode::Return as u8);
                p.bindings.to_mut()[1].expr=last;
                if matches!(depth,1|64|65) {
                    record(&format!("at-read-{depth}"), &p);
                }
            }
            p.derives[0].unsettled=false;
            p.bindings.to_mut()[1].expr=p.derives[1].body;
            record("settled", &p);
            p.derives.clear();
        }
    }
    p.bindings.to_mut()[1]=exact_plan::BindingsRow { id:16, ..value };
    record("editable", &p);
    p.nodes.to_mut()[0].handlers.len=0;
    p.bindings.to_mut()[1]=value;
    record("value-without-handler", &p);
    p.nodes.to_mut()[0].handlers.len=1;
    p.handlers[0].event=EventKind::Change;
    record("value-change", &p);
}
