use super::{link, projection::*};
use exact_plan::*;
fn emit(p: &Plan) {
    use exact_core_plan::AdmissionSite as S;
    let (tabs, nodes, events) = node_tables(p);
    let (q, rows) = raw_layers(p);
    let sites = link::refresh_sites(p)
        .flat_map(|s| match s {
            S::Handler(n, id) => [0, n.0, id.0],
            S::NodeBinding(n, id) => [1, n.0, id.0],
            _ => unreachable!(),
        })
        .collect::<Vec<_>>();
    let flags = [
        link::plan_uses_native_tab_bar(p),
        link::plan_uses_standalone_translate(p),
        link::plan_uses_refresh(p),
    ];
    println!(
        "{}",
        serde_json::json!(["nodes", tabs, nodes, events, rows, q.a, q.text, flags, sites])
    );
}
fn bind(p: &mut Plan, node: usize, kind: BindingKind, id: u16, bytes: &[u8]) {
    let offset = size(p.code.len());
    p.code.to_mut().extend_from_slice(bytes);
    let start = size(p.bindings.len());
    p.bindings.to_mut().push(BindingsRow {
        kind,
        id,
        written: true,
        expr: Code {
            offset,
            len: size(bytes.len()),
        },
    });
    let range = &mut p.nodes.to_mut()[node].bindings;
    if range.len == 0 {
        range.start = start
    }
    range.len += 1;
}
fn word(i: u32) -> Vec<u8> {
    let mut code = vec![2];
    code.extend(i.to_le_bytes());
    code.push(40);
    code
}
pub fn cases(root: &std::path::Path) {
    use BindingKind::{Prop, Style};
    let mut p = contract::compile(
        &std::fs::read_to_string(
            root.join("engine/core-link/tests/fixtures/products/panel.contract"),
        )
        .unwrap(),
    )
    .unwrap();
    let mut node = p.nodes.iter().next().unwrap().clone();
    node.arm = None;
    node.parent = None;
    node.bindings = Default::default();
    node.handlers = Default::default();
    *p.nodes.to_mut() = vec![node; 5];
    p.bindings.to_mut().clear();
    p.handlers.clear();
    p.strings = Default::default();
    for text in [
        "tablist",
        "tab",
        "symbol:home",
        "none",
        "1px",
        "exact-gesture",
        "drag",
        "   ",
        "wrong",
        "symbol",
    ] {
        p.strings.push(text);
    }
    p.code.to_mut().clear();
    for r in &mut p.routes {
        r.tab = true
    }
    for (i, parent) in [(1, 0), (2, 1), (3, 0), (4, 3)] {
        p.nodes.to_mut()[i].parent = Some(NodesId(parent));
        p.nodes.to_mut()[i].node_type = if i % 2 == 0 { 2 } else { 1 };
    }
    bind(&mut p, 0, Prop, 21, &word(0));
    bind(&mut p, 1, Prop, 21, &word(1));
    bind(&mut p, 2, Prop, 1, &word(2));
    bind(&mut p, 3, Prop, 21, &word(1));
    emit(&p);
    bind(&mut p, 4, Prop, 1, &word(2));
    emit(&p);
    for routes in [0, 1, 2] {
        for (i, r) in p.routes.iter_mut().enumerate() {
            r.tab = i < routes
        }
        emit(&p);
    }
    for id in [60, 158, 179] {
        for (key, value) in [(5, 6), (5, 7), (8, 6)] {
            let mut s = p.clone();
            bind(&mut s, 4, Style, id, &word(4));
            emit(&s);
            let mut code = word(key);
            code.pop();
            code.extend(word(value));
            code.pop();
            code.extend([46, 1, 0, 40]);
            let mut malformed = s.clone();
            bind(&mut malformed, 4, Prop, 219, &code);
            emit(&malformed);
            code.truncate(10);
            code.extend([46, 1, 0, 0, 0, 40]);
            bind(&mut s, 4, Prop, 219, &code);
            emit(&s);
            bind(&mut s, 4, Prop, 219, &[3, 40]);
            emit(&s);
        }
    }
    for kind in [2, 3, 4, 5] {
        let mut s = p.clone();
        s.nodes.to_mut()[4].node_type = kind;
        for _ in 0..2 {
            s.handlers.push(HandlersRow {
                event: EventKind::Refresh,
                action: ActionsId(0),
                args: Default::default(),
            });
        }
        s.nodes.to_mut()[4].handlers = HandlersRange { start: 0, len: 2 };
        bind(&mut s, 4, Prop, 121, &[3, 40]);
        bind(&mut s, 4, Prop, 121, &[1, 1, 40]);
        emit(&s)
    }
}
