use crate::ca::{ask, k, text};
use crate::ca_input::tag;

pub(crate) fn child_owns(root: &str, child: &Component) -> String {
    text(k::ct_calls_guard, &[0], root, &child.name, "", "").1
}
fn plan(
    mode: u32,
    items: impl Iterator<Item = (bool, bool)>,
) -> impl Iterator<Item = (usize, u32)> {
    let p = std::iter::once(mode)
        .chain(items.map(|(g, key)| g as u32 | ((key as u32) << 1)))
        .collect::<Vec<_>>();
    let (_, ops) = ask(k::ct_calls_schedule, &p, &[], "", "", &[]);
    (0..ops.len()).step_by(4).map(move |i| {
        let v = u32::from_le_bytes(ops[i..i + 4].try_into().unwrap());
        ((v / 8) as usize, v % 8)
    })
}
fn condition(
    op: u32,
    e: &Expr,
    at: contract_syntax::Span,
    what: &str,
    sc: &Scope,
    sh: &Shapes,
    sink: &mut Sink,
) {
    let t = match infer(e, sc, sh) {
        Ok(t) => t,
        Err(err) => {
            sink.push(err);
            return;
        }
    };
    let (ident, name) = match e {
        Expr::Ident(n, _) => (1, n.as_str()),
        _ => (0, ""),
    };
    let (id, message) = text(
        k::ct_calls_guard,
        &[op, tag(&t), ident],
        name,
        &t.to_string(),
        what,
        "",
    );
    if id != 0 {
        sink.push(TypeError {
            id: ["", "type-timer", "type-task-gate", "type-task-key"][id as usize],
            message,
            span: at,
        })
    }
}
fn gate(
    op: u32,
    g: Option<&Expr>,
    key: Option<&Expr>,
    what: &str,
    sc: &Scope,
    sh: &Shapes,
    sink: &mut Sink,
) {
    let e = match op {
        2 => g,
        3 => key,
        _ => unreachable!(),
    }
    .unwrap();
    condition(op, e, e.span(), what, sc, sh, sink)
}
pub(crate) fn check_gate(
    g: Option<&Expr>,
    key: Option<&Expr>,
    what: &str,
    sc: &Scope,
    sh: &Shapes,
    sink: &mut Sink,
) {
    for (_, op) in plan(3, std::iter::once((g.is_some(), key.is_some()))) {
        gate(op, g, key, what, sc, sh, sink)
    }
}
pub(crate) fn check_tasks(c: &Component, sc: &Scope, sh: &Shapes, sink: &mut Sink) {
    for (i, op) in plan(
        0,
        c.tasks.iter().map(|t| (t.gate.is_some(), t.key.is_some())),
    ) {
        let t = &c.tasks[i];
        match op {
            1 => condition(op, &t.timer.0, t.timer.2, "task", sc, sh, sink),
            _ => gate(op, t.gate.as_ref(), t.key.as_ref(), "task", sc, sh, sink),
        }
    }
}
pub(crate) fn starts_from_request(ex: &Expanded) -> Vec<TypeError> {
    let mut x = crate::ca_input::Tape::requests(ex);
    let mut out = Vec::new();
    loop {
        let (code, message) = text(k::ct_calls_request, &x.p, &x.a, "", "", "");
        if code == 0 {
            return out;
        }
        let i = (code - 1) / 2;
        assert!(i >= x.p[0]);
        let span = if code & 1 == 1 {
            ex.root.states[i as usize].span
        } else {
            ex.instances[ex.state_instances[i as usize] as usize]
                .span
                .unwrap()
        };
        out.push(TypeError {
            id: "type-state-reads-request",
            message,
            span,
        });
        x.p[0] = i + 1
    }
}
