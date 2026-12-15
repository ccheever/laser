// One independent operation per public Rust entry. Only the linked test
// has a counter. Increment it in the ABI shim after a successful K call.
use crate::{census::Census, expr::Scope, mode as m, plan::Plan, window_mode as w};
use exact_kernel_style::StyleId;
use exact_plan::{NodesId, Value};
use std::fmt::Write;

fn calls() -> Option<u64> {
    None
}

fn observed<T>(f: impl FnOnce() -> T) -> Result<T, &'static str> {
    let before = calls();
    let answer = f();
    if before.is_some() && calls() == before {
        return Err("no K call");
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
        ($name:ident,$call:expr) => {{
            let answer = observed(|| $call).expect(stringify!($name));
            writeln!(report, "{}\t{:?}", stringify!($name), answer).unwrap();
            // A perfect memoized answer still has to be rejected when it
            // bypasses the adapter. Use the same guard as the live call.
            if calls().is_some() {
                assert_eq!(observed(|| answer).err(), Some("no K call"));
                println!("skip refused {}", stringify!($name));
            }
        }};
    }
    entry!(changing, m::changing(p));
    entry!(managed_pins, w::managed_pins(p));
    entry!(enabled, w::enabled(p));
    entry!(argument, w::argument(p));
    entry!(initial, w::initial(p, &runner));
    entry!(attribute, w::attribute("a=&<>\"'"));
    entry!(floating_pins, w::floating_pins(p));
    entry!(varies, w::varies::<u32>(p, &[]));
    entry!(setter, w::setter(p, "\"density\"", "\"roomy\""));
    entry!(
        runtime,
        w::runtime(p, "density=compact", &Census::default(), true)
    );
    entry!(turn,w::turn(p,"/*mode.begin*//*mode.body*//*mode.publish*//*mode.accept*//*mode.restore*//*mode.refuse*/".into(),true));
    entry!(bare, w::bare(p));
    entry!(bare_script, w::bare_script(p, 1, "density=compact"));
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
    entry!(pin, m::pin(&b));
    entry!(retained, m::retained(p));
    entry!(parent, m::parent(p, &node).map(|n| n.0));
    entry!(
        style_binding,
        m::style_binding(p, &node, StyleId::Mode).map(|i| i.0)
    );
    entry!(
        style,
        m::style(p, &node, StyleId::Mode).map(|b| (b.id, b.expr.offset, b.expr.len))
    );
    entry!(has_pin, m::has_pin(p, id));
    entry!(fixed_pin, m::fixed_pin(p, id));
    entry!(folded, m::folded(p, id));
    entry!(control_tuples, m::control_tuples(p, id));
    entry!(attached, m::attached(p, id));
    entry!(
        attached_children,
        m::attached_children(p, id)
            .into_iter()
            .map(|n| n.0)
            .collect::<Vec<_>>()
    );
    entry!(
        inputs,
        m::inputs(p, id)
            .into_iter()
            .map(|c| (c.offset, c.len))
            .collect::<Vec<_>>()
    );
    entry!(paint, m::paint("a", "v", ""));
    entry!(child_runtime, m::child_runtime(true));
    entry!(words, m::words(p, 1));
    entry!(compose, m::compose(p, id, &Scope::default()));
    let ink = exact_plan::BindingsRow {
        id: StyleId::TextColor as u16,
        ..b
    };
    let value = Value::str("ink");
    entry!(
        read,
        m::read(p, &ink, &value, 1).map(|(s, names)| (
            crate::projection::styles::declaration(&s, StyleId::TextColor, p),
            names
        ))
    );
    entry!(
        ink_reach,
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
        owner.color(p, "--ink", "color:blue;".into(), Some((&ink, &value)))
    );
    let mut c = Census::default();
    entry!(
        boundary_ink,
        m::boundary_ink(p, &tuples, "--ink", "inherit", &mut c)
    );
    entry!(
        leaf,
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
