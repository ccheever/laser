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

pub(crate) fn site(i: u32) -> Span {
    Span::at(i, 1, i + 1, i % 3)
}
pub fn run() {
    scope_cases();
}
fn bytes(items: impl IntoIterator<Item = u32>) -> Vec<u8> {
    items.into_iter().flat_map(u32::to_le_bytes).collect()
}
fn scope_cases() {
    use crate::{dr_input as io, Ref, Scope};
    let stack = |p: &[u32], code: u32, out: &[u8]| record("stack", p, "", "", "", "", code, out);
    let observe = |s: &Scope| {
        record(
            "scope",
            &io::frame_rows(s, None),
            "",
            "",
            "",
            "",
            s.region_depth(),
            &[],
        );
        for name in ["x", "i", "y", "absent", "outer"] {
            let p = io::frame_rows(s, Some(name));
            let (frame, result) = match s.lookup(name) {
                Some((r, t)) => {
                    let (at, j) = s
                        .frames
                        .iter()
                        .enumerate()
                        .find_map(|(at, f)| {
                            f.names
                                .iter()
                                .position(|v| std::ptr::eq(&v.2, t))
                                .map(|j| (at, j))
                        })
                        .unwrap();
                    (at as u32 + 1, bytes([j as u32, io::reference(r).1]))
                }
                None => (0, Vec::new()),
            };
            record("scope", &p, "", "", "", "", frame, &result)
        }
    };
    let mut empty = Scope::default();
    observe(&empty);
    empty.pop();
    stack(&[3, 0], empty.frames.len() as u32, &[]);
    for r in [
        Ref::Slot(3),
        Ref::Derive(4),
        Ref::Resource(u32::MAX),
        Ref::Mutation(6),
        Ref::Action(8),
        Ref::Prop(1),
        Ref::Param(80),
        Ref::Item(49),
        Ref::Index(55),
        Ref::Bound(19),
        Ref::Local(11),
    ] {
        let mut s = Scope::default();
        s.push(vec![
            ("outer".into(), r, Ty::Number),
            ("x".into(), r, Ty::Bool),
            ("x".into(), Ref::Item(0), Ty::String),
        ]);
        let frame = |s: &Scope| 1 + s.frames.last().unwrap().region as u32;
        stack(&[0], frame(&s), &[]);
        observe(&s);
        s.push_region(None);
        stack(&[1], frame(&s), &[]);
        observe(&s);
        s.push(vec![]);
        observe(&s);
        for idx in [None, Some("i")] {
            s.push_each("x", idx, Ty::Bool);
            let names = &s.frames.last().unwrap().names;
            stack(
                &[2, idx.is_some() as u32],
                frame(&s),
                &bytes(names.iter().map(|x| io::reference(x.1).0)),
            );
            observe(&s);
        }
        s.push_region(Some(("y".into(), Ref::Bound(10), Ty::Number)));
        let prior = s.clone();
        for at in [0, 1, 4, 5] {
            s.push_name_at(at, ("extra".into(), r, Ty::String));
            let pos = s
                .frames
                .iter()
                .rposition(|f| f.names.last().is_some_and(|x| x.0 == "extra"))
                .unwrap();
            stack(&[7, s.frames.len() as u32, at as u32], pos as u32 + 1, &[])
        }
        assert!(prior.lookup("extra").is_none());
        for n in (1..=s.frames.len()).rev() {
            observe(&s);
            s.pop();
            stack(&[3, n as u32], s.frames.len() as u32, &[])
        }
    }
    let mut s = Scope::default();
    for op in [6, 4, 6, 4, 5, 6, 5] {
        let prev = s.in_action() as u32;
        if op == 4 {
            s.enter_action()
        } else if op == 5 {
            s.leave_action()
        }
        stack(&[op, prev], s.in_action() as u32, &[])
    }
    for name in ["", "App", "éλ"] {
        s.component = name.into();
        record(
            "stack",
            &[8],
            name,
            "",
            "",
            "",
            s.component().len() as u32,
            &[],
        );
    }
    let keys = [
        Span::at(1, 2, 3, 4),
        Span::at(2, 2, 3, 4),
        Span::at(1, 3, 3, 4),
        Span::at(1, 2, 4, 4),
        Span::at(1, 2, 3, 5),
    ];
    let mut store = vec![];
    for i in 0..=keys.len() + 1 {
        for key in keys {
            let mut q = vec![2];
            q.extend(io::span(key));
            q.extend_from_slice(&store);
            let v = s.write_id(key);
            record("scope", &q, "", "", "", "", v.is_some() as u32, &bytes(v))
        }
        if i <= keys.len() {
            let key = keys[i % keys.len()];
            let id = if i == keys.len() { u32::MAX } else { i as u32 };
            let mut q = vec![9];
            q.extend(io::span(key));
            q.push(id);
            s.push_write_id(key, id);
            let mut row = io::span(key).to_vec();
            row.push(s.write_id(key).unwrap());
            stack(&q, 1, &bytes(row.iter().copied()));
            store.extend(row)
        }
    }
    for name in [
        "amount", "amount#0", "amount@0", "a@mount", "am#ount", "name", "x",
    ] {
        for ty in [
            Ty::Bool,
            Ty::Unknown,
            Ty::Action(None),
            Ty::Action(Some(vec![])),
        ] {
            let mut s = Scope::default();
            s.push(vec![(name.into(), Ref::Local(0), ty.clone())]);
            let value = s.suggest(&name.to_uppercase());
            record(
                "scope",
                &[3, io::tag(&ty)],
                name,
                "",
                "",
                "",
                value.is_some() as u32,
                &[],
            )
        }
    }
}
