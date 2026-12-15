// One independent operation per public Rust entry. Only the linked test
// has a counter. Increment it in the ABI shim after a successful K call.
use crate::{census::Census, expr::Scope, mode as m, plan::Plan, window_mode as w};
use exact_kernel_style::StyleId;
use exact_plan::{NodesId, Value};
use std::fmt::Write;

// The linked test substitutes the instrumented ABI hooks here.
fn calls(_export: &str) -> Option<usize> {
    None
}
fn incidental() {}

fn observed<T>(export: &str, f: impl FnOnce() -> T) -> Result<T, &'static str> {
    let before = calls(export);
    let answer = f();
    if before.is_some() && calls(export) == before {
        return Err("missing expected K export");
    }
    Ok(answer)
}

#[test]
fn entry_points() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("app.contract");
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/mode-viewport");
    std::fs::copy(dir.join("app.json"), temp.path().join("app.json")).unwrap();
    std::fs::write(&path,"component App:\n  action flip:\n    setMode(\"density\", \"roomy\")\n  view:\n    column color=\"ink\" gap=\"space\":\n      button \"Flip\" press=flip -exact-mode=\"density=roomy\"\n").unwrap();
    std::fs::write(temp.path().join("app.forma"),"forma pins\n\naxes\n  density = compact | roomy\n\ntheme\n  space = 4px\n    when density=roomy: 8px\n  ink = #aabbcc\n    when density=roomy: #334455\n").unwrap();
    let (raw, _) = contract::compile_path_mapped(&path).unwrap();
    let runner = crate::projection::boot(raw.clone(), "/").unwrap();
    exact_plan_kernel_helpers::bridge::role_overrides(&raw);
    let p = &Plan::new(&raw);
    let mut report = String::new();
    macro_rules! entry {
        ($name:ident,$export:ident,$call:expr) => {{
            let export = stringify!($export);
            let answer = observed(export, || $call).expect(stringify!($name));
            writeln!(report, "{}\t{:?}", stringify!($name), answer).unwrap();
            if calls(export).is_some() {
                // Both a pure bypass and a real but unrelated K call must
                // fail, even when returning the exact answer just observed.
                let missing = Some("missing expected K export");
                assert_eq!(observed(export, || &answer).err(), missing);
                println!("skip refused {}", stringify!($name));
                let before = calls("web_modes_any").unwrap();
                assert_eq!(
                    observed(export, || {
                        incidental();
                        &answer
                    })
                    .err(),
                    missing
                );
                assert_eq!(calls("web_modes_any"), Some(before + 1));
                println!("incidental refused {}", stringify!($name));
            }
        }};
    }
    entry!(changing, web_modes_changing, m::changing(p));
    entry!(managed_pins, web_modes_managed, w::managed_pins(p));
    entry!(enabled, web_modes_enabled, w::enabled(p));
    entry!(argument, web_modes_argument, w::argument(p));
    entry!(initial, web_modes_initial, w::initial(p, &runner));
    entry!(attribute, web_modes_attribute, w::attribute("a=&<>\"'"));
    entry!(floating_pins, web_modes_floating, w::floating_pins(p));
    entry!(varies, web_modes_varies, w::varies::<u32>(p, &[]));
    entry!(
        setter,
        web_modes_setter,
        w::setter(p, "\"density\"", "\"roomy\"")
    );
    entry!(
        runtime,
        web_window_mode_emit,
        w::runtime(p, "density=compact", &Census::default(), true)
    );
    entry!(turn, web_modes_turn,w::turn(p,"/*mode.begin*//*mode.body*//*mode.publish*//*mode.accept*//*mode.restore*//*mode.refuse*/".into(),true));
    entry!(bare, web_modes_candidate, w::bare(p));
    entry!(
        bare_script,
        web_modes_bare_script,
        w::bare_script(p, 1, "density=compact")
    );
    let id = NodesId(
        p.nodes
            .iter()
            .position(|n| {
                n.bindings
                    .iter()
                    .any(|i| p.binding(i).id == StyleId::Mode as u16)
            })
            .unwrap() as u32,
    );
    let node = p.node(id);
    let b = p.binding(
        node.bindings
            .iter()
            .find(|&i| p.binding(i).id == StyleId::Mode as u16)
            .unwrap(),
    );
    entry!(pin, web_modes_pin, m::pin(&b));
    entry!(retained, web_modes_retained, m::retained(p));
    entry!(parent, web_modes_parent, m::parent(p, &node).map(|n| n.0));
    entry!(
        style_binding,
        web_modes_style_binding,
        m::style_binding(p, &node, StyleId::Mode).map(|i| i.0)
    );
    entry!(
        style,
        web_modes_style_binding,
        m::style(p, &node, StyleId::Mode).map(|b| (b.id, b.expr.offset, b.expr.len))
    );
    entry!(has_pin, web_modes_style_binding, m::has_pin(p, id));
    entry!(fixed_pin, web_modes_fixed, m::fixed_pin(p, id));
    entry!(folded, web_modes_folded, m::folded(p, id));
    entry!(control_tuples, web_modes_control, m::control_tuples(p, id));
    entry!(attached, web_modes_attached, m::attached(p, id));
    entry!(
        attached_children,
        web_modes_children,
        m::attached_children(p, id)
            .into_iter()
            .map(|n| n.0)
            .collect::<Vec<_>>()
    );
    entry!(
        inputs,
        web_modes_inputs,
        m::inputs(p, id)
            .into_iter()
            .map(|c| (c.offset, c.len))
            .collect::<Vec<_>>()
    );
    entry!(paint, web_modes_paint, m::paint("a", "v", ""));
    entry!(
        child_runtime,
        web_modes_child_runtime,
        m::child_runtime(true)
    );
    entry!(words, web_modes_words, m::words(p, 1));
    entry!(
        compose,
        web_modes_compose,
        m::compose(p, id, &Scope::default())
    );
    let ink = exact_plan::BindingsRow {
        id: StyleId::TextColor as u16,
        ..b
    };
    let value = Value::str("ink");
    entry!(
        read,
        web_mode_read,
        m::read(p, &ink, &value, 1).map(|(s, names)| (
            crate::projection::styles::declaration(&s, StyleId::TextColor, p),
            names
        ))
    );
    entry!(
        ink_reach,
        web_modes_ink_reach,
        m::ink_reach(p).map(|v| v
            .into_iter()
            .map(|i| (i.reads, i.pin, i.carries, i.resets, i.slots))
            .collect::<Vec<_>>())
    );
    let tuples = [0, 1].into_iter().collect::<m::Tuples>();
    let owner = m::Ink {
        carries: true,
        slots: tuples.clone(),
        ..Default::default()
    };
    entry!(
        color,
        web_modes_color,
        owner.color(p, "--ink", "color:blue;".into(), Some((&ink, &value)))
    );
    let mut c = Census::default();
    entry!(
        boundary_ink,
        web_modes_boundary,
        m::boundary_ink(p, &tuples, "--ink", "inherit", &mut c)
    );
    entry!(
        leaf,
        web_modes_leaf,
        m::leaf(p, &ink, &value, &tuples, &mut c).map(|(d, read)| (
            d.text,
            d.root_height,
            d.paired,
            read
        ))
    );
    std::fs::write(
        std::path::PathBuf::from(std::env::var_os("EXACT_MODE_PINS_OUT").unwrap()).join("answers"),
        report,
    )
    .unwrap();
}
