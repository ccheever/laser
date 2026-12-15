use crate::{Shapes, Ty, TypeError};
use contract_syntax::{Expr, Span};
use std::fmt::Write;

fn hex(s: &[u8]) -> String {
    let mut text = String::new();
    for x in s {
        write!(text, "{x:02x}").unwrap();
    }
    text
}
pub(crate) fn record(
    op: &str,
    p: &[u32],
    a: &str,
    b: &str,
    c: &str,
    d: &str,
    code: u32,
    output: &[u8],
) {
    let words = p.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<_>>();
    println!(
        "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}!",
        op,
        hex(&words),
        hex(a.as_bytes()),
        hex(b.as_bytes()),
        hex(c.as_bytes()),
        hex(d.as_bytes()),
        code,
        hex(output)
    )
}

#[path = "ca_input.rs"]
pub(crate) mod ca_input;
use crate::{tasks, Ref, Scope, Sink};
use contract_syntax::{Component, IdCarrier, Sequence, Task, TaskKind};
pub(crate) fn site(i: u32) -> Span {
    Span::at(i, 1, i, i + 1)
}
fn app() -> Component {
    contract_syntax::parse("component App\n  view\n    text \"x\"\n")
        .unwrap()
        .components
        .remove(0)
}
fn task(e: Expr, i: u32) -> Task {
    Task {
        name: "t".into(),
        kind: TaskKind::Every,
        gate: None,
        key: None,
        timer: (e, "run".into(), site(i)),
        options: vec![],
        span: site(i),
    }
}
fn seq(e: Expr, i: u32) -> Sequence {
    Sequence {
        name: "q".into(),
        gate: None,
        key: None,
        tracks: e,
        options: vec![],
        ended: None,
        span: site(i),
    }
}
fn types() -> Vec<Ty> {
    vec![
        Ty::Enum(vec!["a".into()]),
        Ty::Id("N".into(), IdCarrier::Number),
        Ty::TaggedEnum("K".into()),
        Ty::Number,
        Ty::String,
        Ty::Bool,
        Ty::Unit,
        Ty::Option(Box::new(Ty::Bool)),
        Ty::List(Box::new(Ty::Number)),
        Ty::BoundedList(Box::new(Ty::String), 5),
        Ty::Record("R".into()),
        Ty::Action(None),
        Ty::Unknown,
    ]
}
pub fn run() {
    schedule();
    play_cases::run();
    request_cases::run();
    post_cases::run();
    name_cases::run();
    inv::run();
    bind_cases::run();
    flows::run();
    actions_cases::run();
}
fn schedule() {
    let sh = Shapes::default();
    let mut c = app();
    let blank = Scope::default();
    for name in ["App", "$a", "β"] {
        c.name = name.into();
        record(
            "guard",
            &[0],
            "Root",
            name,
            "",
            "",
            0,
            tasks::child_owns("Root", &c).as_bytes(),
        );
        c.sequences = vec![seq(Expr::Bool(true, site(1)), 1)];
        let mut s = Sink::default();
        tasks::sequences::check(&c, false, &blank, &sh, &mut s);
        assert_eq!(s.errors[0].id, "type-child-resource");
        record(
            "guard",
            &[5],
            name,
            "q",
            "",
            "",
            5,
            s.errors[0].message.as_bytes(),
        );
    }
    for (e, t) in types()
        .into_iter()
        .map(|t| (Expr::Ident("foo".into(), site(1)), t))
        .chain([
            (Expr::Str("x".into(), site(1)), Ty::String),
            (Expr::Number(2., site(1)), Ty::Number),
        ])
    {
        let mut sc = Scope::default();
        sc.push(vec![("foo".into(), Ref::Slot(0), t.clone())]);
        let ident = matches!(e, Expr::Ident(..));
        for (op, what) in [(1, "task"), (2, "task"), (3, "task"), (3, "sequence")] {
            let mut sink = Sink::default();
            if op == 1 {
                c.tasks = vec![task(e.clone(), 1)];
                tasks::check_tasks(&c, &sc, &sh, &mut sink)
            } else {
                tasks::check_gate(
                    (op == 2).then_some(&e),
                    (op == 3).then_some(&e),
                    what,
                    &sc,
                    &sh,
                    &mut sink,
                )
            }
            let (id, msg) = sink.errors.first().map_or((0, ""), |err| {
                assert_eq!(
                    err.id,
                    ["", "type-timer", "type-task-gate", "type-task-key"][op as usize]
                );
                assert_eq!(err.span, site(1));
                (op, err.message.as_str())
            });
            record(
                "guard",
                &[op, input::tag(&t), ident as u32],
                if ident { "foo" } else { "" },
                &t.to_string(),
                what,
                "",
                id,
                msg.as_bytes(),
            );
        }
    }
    for mode in 0..4 {
        for masks in [vec![], vec![0], vec![1], vec![2], vec![3], vec![3, 1, 0, 2]] {
            if mode == 3 && masks.len() != 1 {
                continue;
            }
            let mut data = vec![mode];
            data.extend(&masks);
            c.tasks.clear();
            c.sequences.clear();
            let mut sites = Vec::new();
            let mut s = Sink::default();
            for (j, &mask) in masks.iter().enumerate() {
                let n = 8 * j as u32;
                let gate = (mask & 1 != 0).then(|| Expr::Number(3., site(n + 2)));
                let key = (mask & 2 != 0).then(|| Expr::List(vec![], site(n + 3)));
                let mut t = task(Expr::Bool(true, site(n + 1)), n + 1);
                t.gate = gate.clone();
                t.key = key.clone();
                c.tasks.push(t);
                let mut q = seq(Expr::Number(1., site(n + 4)), n + 5);
                q.gate = gate.clone();
                q.key = key.clone();
                c.sequences.push(q);
                if mode == 3 {
                    tasks::check_gate(gate.as_ref(), key.as_ref(), "task", &blank, &sh, &mut s)
                }
            }
            match mode {
                0 => tasks::check_tasks(&c, &blank, &sh, &mut s),
                1 | 2 => tasks::sequences::check(&c, mode == 1, &blank, &sh, &mut s),
                _ => {}
            }
            for e in s.errors {
                let k = (1..=8 * masks.len() as u32)
                    .find(|&i| site(i) == e.span)
                    .unwrap();
                sites.extend(k.to_le_bytes());
            }
            record("schedule", &data, "", "", "", "", 0, &sites)
        }
    }
}
#[path = "play_cases.rs"]
mod play_cases;
#[path = "request_cases.rs"]
mod request_cases;
pub(crate) use ca_input as input;
#[path = "name_cases.rs"]
mod name_cases;
#[path = "post_cases.rs"]
mod post_cases;
#[path = "post_input.rs"]
mod post_input;

#[path = "invoke_cases.rs"]
pub(crate) mod inv;

#[path = "bind_cases.rs"]
mod bind_cases;
#[path = "flow_cases.rs"]
pub(crate) mod flows;

#[path = "act_input.rs"]
pub(crate) mod act_input;
#[path = "action_cases.rs"]
pub(crate) mod actions_cases;
