// The application library is unmodified. Compile the private field functions
// by path, with their original public literal_string method in scope.
use exact_apple_tool::selection::{self, accessibility, literal_string, native};
#[path = "../src/selection/fields.rs"]
mod fields;
use exact_apple_tool::Result;
use exact_engine_origin::ClockEntries;
include!("at_catalogue.in");
include!("at_property.in");
use exact_plan::{BindingKind, EventKind, Plan};
use exact_schema::{NodeType, PropId};
include!("at_link_types.in");
include!("at_links.in");
include!("at_origin.in");
include!("at_registry_types.in");
include!("at_registry.in");
include!("at_access_cases.in");
include!("at_styles.in");
include!("at_parents.in");
include!("at_viewport.in");
include!("at_wake.in");
include!("at_kind_type.in");
include!("at_kinds.in");
include!("at_tier.in");
include!("at_hints.in");
include!("at_rulings.in");
include!("at_handles.in");
include!("at_glyph.in");
include!("at_transforms.in");
include!("at_conflicts.in");
include!("at_roster.in");
include!("at_draw_body.in");
include!("at_draw.in");
include!("at_worker.in");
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
    let ids = [PropId::TestId, PropId::TransferFiles, PropId::Autofocus];
    let generic = (0..=ids.len()).map(|i| native_property(p, &ids[..i])).collect::<Vec<_>>();
    let scene = name.starts_with("scene-").then(|| {
        let mut kinds = exact_scene_images::Kind::SPELLINGS.split_whitespace().collect::<Vec<_>>();
        kinds.extend(["", "image", "BOX", "Img", "Box ", "Button\0", "Switch", "é"]);
        let named = kinds.into_iter().map(|kind| (kind, native(p, kind))).collect::<Vec<_>>();
        let controls = p.nodes.iter().enumerate().filter(|(_, n)| n.node_type == NodeType::Control as u8)
            .map(|(i,n)| (i, control_kind(p,&n).unwrap() as u32)).collect::<Vec<_>>();
        let (display, pool) = views::display(p);
        let widgets = [(false,false), (false,true), (true,false), (true,true)].map(|(canvas, all)| {
            json!({"canvas":canvas, "all":all, "checks":{
                "select_control":select_control(p, canvas, all), "slider":slider(p, canvas, all),
                "switch_control":switch_control(p, canvas, all), "date_picker":date_picker(p, canvas, all)
            }})
        });
        json!({"display":display, "pool":hex(&pool), "widgets":widgets, "names":named, "controls":controls, "hit":image_control_hit(p), "sites":views::sites(p)})
    });
    let roots = (name == "bound").then(|| {
        let original = include!("at_symbols.in");
        let mut cases = vec![original, "", "Image", "imagepixels", "ImageLoaderImageLoader",
            "ImagePixels\0ImageDiskCache\nx", "SceneImageVie", "xéImageDecodeSchedulerZ",
            "exact_images_snapshot_source exact_images_clock_shown_create ImagePixels ImageDiskCache ImageDecodeScheduler ImageLoader SceneImageView"];
        cases.extend(["SceneImageView", "ImageLoader", "ImageDecodeScheduler", "ImageDiskCache",
            "ImagePixels", "exact_images_clock_shown_create", "exact_images_snapshot_source"]);
        cases.into_iter().map(|s| (hex(s.as_bytes()), selection::image_roots(s))).collect::<Vec<_>>()
    });
    let canvas = (name.starts_with("canvas-") || name == "stride-32").then(|| {
        let hello = exact_apple_tool::root().join("apps/hello");
        let missing = hello.join("data");
        assert!(hello.join("data/Cargo.toml").is_file());
        assert!(!missing.join("data/Cargo.toml").is_file());
        let requested = [&hello, &missing].map(|app|
            [false, true].map(|compile| app_drawers_requested(p, app, compile)));
        let entry = [&hello, &missing].map(|app|
            [false,true].map(|compile|app_canvas(p,app,compile).unwrap().len()));
        let residents = [None,Some(hello.as_path())].map(|target| {
            let row=resident_canvas(p,&hello,target).unwrap();
            (row.has_undrawn,row.single_refusal)
        });
        let colours = p.nodes.iter().enumerate()
            .filter(|(_, n)| n.node_type == NodeType::Canvas as u8)
            .flat_map(|(i, n)| [(i, "rectangle"), (31, "é\nβ"), (u32::MAX as usize, ""), (usize::MAX, "wide")]
                .map(|(site, label)| (i, site, hex(label.as_bytes()),
                    check_canvas_colour(p, n, site, label).err().map(|e| hex(e.to_string().as_bytes())))))
            .collect::<Vec<_>>();
        json!({"requested":requested, "colours":colours,"entry":entry,"residents":residents})
    });
    println!("{}", json!({
        "access":name.starts_with("role-").then(|| [selection::accessibility(p),selection::landmarks(p),
             status_announcements(p),separator_keys(p)]),
        "canvas":canvas, "roots":roots, "scene":scene,
        "router":p.router.is_some(), "generic":generic,
        "features":{"heading":selection::heading(p),
                    "test_identifiers":selection::test_identifiers(p),
                    "autofocus":selection::autofocus(p),
                    "drag_links":selection::drag_links(p),
                    "drag_assets":selection::drag_assets(p),
                    "spring_links":selection::spring_links(p),
                    "hrefs":selection::hrefs(p),
                    "viewport":selection::viewport(p),
                    "navigation_chrome":selection::navigation_chrome(p),
                    "local_drops":selection::local_drops(p),
                    "keyboard_geometry":selection::keyboard_geometry(p)},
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

include!("at_app_inputs.in");

fn main() {
    for (slot, &name) in views::STYLE_LABELS.iter().enumerate() {
        let (original,_,_,_)=exact_scene_images::uikit_style(slot as u32).unwrap();
        assert_eq!(original,name);
        println!("{}",json!({"label_id":slot,"slot":slot,"label":original}));
    }
    for (id,slot,name) in [(65536,256,"pan"),(65611,257,"heightDragFor"),(65612,258,"transformDragFor")] {
        println!("{}",json!({"label_id":id,"slot":slot,"label":name}));
    }
    for (name, plan) in control_apps() {
        record(&format!("scene-{name}"), &plan);
    }
    let (bound, submitted, pad_without_handler, pad_with_handler, no_fields) = include!("at_inputs.in");
    for (name, plan) in [("bound", &bound), ("submitted", &submitted), ("pad", &pad_without_handler),
                         ("pad-submit", &pad_with_handler), ("no-fields", &no_fields)] {
        record(name, plan);
        hint_record(plan);
    }
    for app in ["hello", "apple-images", "apple-navigation", "apple-list", "notes", "apple-fields"] {
        let path = exact_apple_tool::root().join(format!("apps/{app}/app.contract"));
        record(app, &contract::compile_path(&path).unwrap());
    }
    let password = include!("at_password.in");
    record("password-app", &password);
    editor_cases(&bound);
    property_cases(&bound);
    include!("at_scene.in");
    scene_cases(&bound);
    record("scene-switch-original", &include!("at_switch.in"));
    let hello = exact_apple_tool::root().join("apps/hello/app.contract");
    record("scene-switch-hello", &contract::compile_path(&hello).unwrap());
    canvas_cases();
    style_cases(&bound);
    parent_cases(&bound);
    viewport_cases(&bound);
    wake_cases(&bound);
    tier_cases(&bound);
    transform_cases(&bound);
    conflict_cases(&bound);
    handle_cases(&bound);
    ruling_cases(&bound);
    hint_cases(&bound);
    roster_cases();
    draw_cases();
    worker_cases();
    fetch_cases();
    publish_cases();
    kind_cases(&bound);
    access_cases(&bound);
    grid_cases(&bound);
    registry_cases();
    link_cases(&bound);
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

fn property_cases(bound: &Plan) {
    let path = exact_apple_tool::root().join("apps/apple-navigation/app.contract");
    let navigation = contract::compile_path(&path).unwrap();
    assert!(navigation.router.is_some());
    let mut p = bound.clone();
    let original = p.bindings.get(0).unwrap();
    p.nodes.to_mut().clear();
    p.handlers.truncate(1);
    p.handlers[0].event = EventKind::Input;
    let mut first = original;
    first.kind = BindingKind::Prop;
    first.id = 0;
    *p.bindings.to_mut() = vec![first, first];
    for id in [11, 14, 21, 40, 112, 220, 259, 318, 320, 322, 324, 329, 330] {
        for kind in [BindingKind::Style, BindingKind::Prop] {
            p.bindings.to_mut()[1] = exact_plan::BindingsRow { kind, id, ..original };
            record(&format!("property-{id}-{}", kind as u8), &p);
        }
        if matches!(id, 40 | 220 | 259) {
            p.router = navigation.router.clone();
            record(&format!("router-{id}"), &p);
            p.router = None;
        }
    }
    p.bindings.to_mut()[1] = first;
    let mut second = p.handlers[0].clone();
    second.event = EventKind::Navigate;
    p.handlers.push(second);
    record("navigate-without-router", &p);
    p.router = navigation.router;
    record("navigate-with-router", &p);
    p.handlers[1].event = EventKind::Keyboardgeometrychange;
    record("router-keyboard", &p);
    p.router = None;
    for event in [EventKind::Dragenter, EventKind::Dragleave, EventKind::Dragover, EventKind::Input] {
        p.handlers[1].event = event;
        p.bindings.to_mut()[0] = first;
        record(&format!("drag-alone-{}", event as u8), &p);
        p.bindings.to_mut()[0].id = 322;
        record(&format!("drag-type-{}", event as u8), &p);
    }
    p.bindings.to_mut()[1].id = 324;
    record("accept-and-type", &p);
}

fn scene_cases(bound: &Plan) {
    use exact_plan::{Code, NodesId, Opcode};
    let mut p = bound.clone();
    let mut node = p.nodes.get(0).unwrap();
    node.parent = None;
    node.arm = None;
    node.bindings = exact_plan::BindingsRange { start:0, len:0 };
    let image = exact_plan::NodesRow { node_type:NodeType::Image as u8,
        parent:Some(NodesId(0)), ..node };
    for kind in (0u8..=38).chain([255]) {
        node.node_type = kind;
        *p.nodes.to_mut() = vec![node];
        record(&format!("scene-kind-{kind}"), &p);
    }
    for kind in [NodeType::Control, NodeType::Pressable, NodeType::Text, NodeType::View] {
        node.node_type = kind as u8;
        *p.nodes.to_mut() = vec![node, image];
        record(&format!("scene-parent-{kind:?}"), &p);
    }
    node.node_type = NodeType::Control as u8;
    node.bindings.len = 3;
    *p.nodes.to_mut() = vec![image, node];
    p.nodes.to_mut()[0].parent = Some(NodesId(1));
    let mut prop = p.bindings.get(0).unwrap();
    prop.kind = BindingKind::Prop;
    let mut expression = |word: &str| {
        let id = p.strings.len() as u32;
        p.strings.push(word);
        let offset = p.code.len() as u32;
        let code = p.code.to_mut();
        code.push(Opcode::Str as u8);
        code.extend(id.to_le_bytes());
        code.push(Opcode::Return as u8);
        Code { offset, len:6 }
    };
    let switch = expression("switch");
    let words = ["button", "progress", "file", "select", "range", "date", "time",
                 "datetime-local", "radio", "other", "Button", "checkbox", "", "switch"];
    let expressions = words.map(&mut expression);
    let dynamic = Code { offset:0, len:0 };
    for (word, expr) in words.into_iter().zip(expressions) {
        let ty = exact_plan::BindingsRow { id:15, expr, ..prop };
        let role = exact_plan::BindingsRow { id:21, expr:switch, ..prop };
        let empty = exact_plan::BindingsRow { id:0, expr:dynamic, ..prop };
        *p.bindings.to_mut() = vec![empty, ty, role];
        record(&format!("scene-switch-{word}"), &p);
        p.bindings.to_mut()[2] = empty;
        record(&format!("scene-type-{word}"), &p);
        if word == "select" {
            p.bindings.to_mut()[2] = exact_plan::BindingsRow { expr:dynamic, ..ty };
            record("scene-select-overwritten", &p);
            let index = p.derives.len() as u32;
            p.derives.push(exact_plan::DerivesRow { name:exact_plan::StrId(0), ty:exact_plan::TypesId(0),
                                                    body:expr, owner:None, unsettled:true });
            let alias = Code { offset:p.code.len() as u32, len:6 };
            p.code.to_mut().push(Opcode::LoadDerive as u8);
            p.code.to_mut().extend(index.to_le_bytes());
            p.code.to_mut().push(Opcode::Return as u8);
            *p.bindings.to_mut() = vec![empty, exact_plan::BindingsRow { expr:alias, ..ty }, empty];
            record("scene-select-indirect", &p);
        }
        if word == "progress" {
            for id in [17, 274, 273] {
                p.bindings.to_mut()[2].id = id;
                record(&format!("scene-progress-{id}"), &p);
            }
        }
        if word == "button" {
            for (i, rows) in [
                [role, empty, empty],
                [ty, exact_plan::BindingsRow { expr:dynamic, ..ty }, empty],
                [role, exact_plan::BindingsRow { expr:dynamic, ..role }, empty],
                [empty, exact_plan::BindingsRow { kind:BindingKind::Style, ..ty }, empty],
                [empty, exact_plan::BindingsRow { kind:BindingKind::Style, ..role }, empty],
            ].into_iter().enumerate() {
                *p.bindings.to_mut() = rows.to_vec();
                record(&format!("scene-last-{i}"), &p);
            }
        }
    }
    p.strings = Default::default();
    p.bindings.to_mut().clear();
    node.bindings.len = 0;
    *p.nodes.to_mut() = vec![node; 32];
    record("scene-empty-strings-32", &p);
}

fn canvas_cases() {
    let [mut bad, dynamic, good] = include!("at_canvas.in");
    record("canvas-p3", &bad);
    record("canvas-computed", &dynamic);
    record("canvas-srgb", &good);
    let mut node = bad.nodes.get(0).unwrap();
    let prop = bad.bindings.iter().find(|b| b.kind==BindingKind::Prop && b.id==250).unwrap();
    let colour = good.bindings.iter().find(|b| b.kind==BindingKind::Prop && b.id==250).unwrap();
    let mut absent = node;
    absent.node_type = NodeType::Text as u8;
    absent.bindings.len = 0;
    node.bindings = exact_plan::BindingsRange { start:1, len:2 };
    *bad.nodes.to_mut() = vec![absent, node];
    let other = exact_plan::BindingsRow { id:249, ..prop };
    *bad.bindings.to_mut() = vec![prop, other, prop];
    record("canvas-late", &bad);
    bad.bindings.to_mut()[2].kind = BindingKind::Style;
    record("canvas-style", &bad);
    bad.bindings.to_mut()[2].kind = BindingKind::Prop;
    bad.bindings.to_mut()[2].id = 251;
    record("canvas-without", &bad);
    bad.nodes.to_mut()[1].bindings.len = 0;
    record("canvas-empty-span", &bad);
    let mut two = good;
    *two.nodes.to_mut() = vec![node];
    let expr = exact_plan::Code { offset:0, len:0 };
    let unknown = exact_plan::BindingsRow { expr, ..colour };
    *two.bindings.to_mut() = vec![unknown, colour, unknown];
    record("canvas-first-srgb", &two);
    two.bindings.to_mut().swap(1, 2);
    record("canvas-first-dynamic", &two);
    let id = two.strings.len() as u32;
    two.strings.push("SRGB");
    let expr = exact_plan::Code { offset:two.code.len() as u32, len:6 };
    two.code.to_mut().push(exact_plan::Opcode::Str as u8);
    two.code.to_mut().extend(id.to_le_bytes());
    two.code.to_mut().push(exact_plan::Opcode::Return as u8);
    two.bindings.to_mut()[1].expr = expr;
    record("canvas-case", &two);
}
