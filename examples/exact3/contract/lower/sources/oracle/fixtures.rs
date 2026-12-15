use contract_syntax::{Component, Expr, Sequence, Span, Task, TaskKind};
use contract_types::{Ref, Scope, Ty};
use exact_plan::{ActionsId, Code, TypesId, Value, builder::PlanBuilder};
mod pages;
mod timers;
mod tools;
mod error {
    pub(crate) use crate::{LowerError, err_one};
}
include!("tool_cases.rs");
mod surface;
struct Lowerer<'a> {
    root: &'a Component,
    b: PlanBuilder,
    actions: Vec<ActionsId>,
    bad_key: bool,
    derives: Vec<exact_plan::DerivesId>,
    types: contract_types::Types,
}
fn err<T>(id: &'static str, message: impl Into<String>, span: Span) -> Result<T, LowerError> {
    Err(LowerError {
        id,
        message: message.into(),
        span,
    })
}
fn err_one(id: &'static str, message: impl Into<String>, span: Span) -> Vec<LowerError> {
    vec![LowerError {
        id,
        message: message.into(),
        span,
    }]
}
impl<'a> Lowerer<'a> {
    fn new(root: &'a Component) -> Self {
        Self {
            root,
            b: PlanBuilder::new(0, 0),
            actions: vec![ActionsId(0), ActionsId(1)],
            bad_key: false,
            derives: (0..3).map(exact_plan::DerivesId).collect(),
            types: Default::default(),
        }
    }
    fn expr_code(&mut self, e: &Expr, _: &Scope, _: u16) -> Result<Code, LowerError> {
        if self.bad_key {
            let mut a = exact_plan::asm::Asm::new();
            a.load_item(0);
            return Ok(self.b.code(a));
        }
        let Expr::Number(n, _) = e else { panic!() };
        Ok(self.b.constant(&Value::Number(*n)))
    }
    fn ty_id(&mut self, _: &Ty) -> Result<TypesId, LowerError> {
        Ok(TypesId(9))
    }
}
fn packet(op: u32, p: &Pack, params: &[u32], want: &[u32], text: &str) {
    println!(
        "packet\t{}\t{op}\t{}\t{}\t{}\t{}",
        hex(&p.data),
        words(&p.rows),
        words(params),
        words(want),
        hex(text.as_bytes())
    );
}
fn fixtures() {
    let f=contract_syntax::parse("component App:\n  state a = 0\n  action moveA:\n    a = 2\n  action tick:\n    a = 1\n  view:\n    text \"app\"\n").unwrap();
    let root = &f.components[0];
    let span = root.actions[0].span;
    let number = |x| Expr::Number(x, span);
    for (r, t, bad, cap) in [
        (0, 9, false, 1),
        (2, 8, false, 2),
        (2, 9, true, 3),
        (2, 9, false, 1),
        (2, 9, false, u32::MAX),
    ] {
        let mut l = Lowerer::new(root);
        l.bad_key = bad;
        let mut scope = Scope::default();
        scope.push(vec![(
            "items".into(),
            if r == 2 {
                Ref::Resource(0)
            } else {
                Ref::Slot(0)
            },
            if t == 9 {
                Ty::BoundedList(Box::new(Ty::Number), 1)
            } else {
                Ty::List(Box::new(Ty::Number))
            },
        )]);
        let id = l.b.resource("items", "get", &[], TypesId(1), None);
        let pg = contract_syntax::ResourcePages {
            cursor: "token".into(),
            cursor_ty: contract_syntax::TypeExpr::Named("string".into(), span),
            page: "item".into(),
            params: vec![],
            prev: None,
            next: number(42.0),
            max_pages: cap,
            span,
        };
        let args = [id.0, r, t, cap, bad as u32];
        match l.lower_pages(id, "items", &pg, &Ty::String, &scope) {
            Ok(()) => {
                let v = &l.b.plan().resource_pages[0];
                packet(
                    1,
                    &Pack::default(),
                    &args,
                    &[5, v.resource.0, v.max_pages],
                    "",
                )
            }
            Err(e) => packet(
                1,
                &Pack::default(),
                &args,
                &[match e.id {
                    "lower-pages-type" => 6,
                    "lower-pages-input" => 7,
                    _ => panic!(),
                }],
                &e.message,
            ),
        }
    }
    for kind in [
        TaskKind::Every,
        TaskKind::After,
        TaskKind::Frame,
        TaskKind::Change,
    ] {
        let mut cases = Vec::new();
        for n in [
            0.0,
            -0.5,
            0.5,
            1.0,
            1.5,
            4294967295.0,
            4294967296.0,
            f64::INFINITY,
            f64::NAN,
        ] {
            cases.push((number(n), "", false, false));
        }
        cases.push((Expr::Ident("a".into(), span), "", false, false));
        for opts in [
            "",
            "wait frame",
            "wait update",
            "wait idle max 1",
            "max 4294967295 wait scrollend",
            "wait foo",
            "wait 1",
            "wait idle wait frame",
            "max 1",
            "max 0",
            "max 1.5",
            "wait update max 2",
            "tolerance 1",
            "tolerance 0 wait idle",
            "tolerance 1 wait idle",
            "tolerance 0 tolerance 0",
            "tolerance 4294967295",
            "tolerance 4294967296",
            "bogus 1",
            "max a",
            "wait idle max 1 max 1",
        ] {
            cases.push((number(25.0), opts, true, true));
        }
        cases.push((number(5.0), "", true, false));
        cases.push((number(5.0), "", false, true));
        for (ms, opts, gate, key) in cases {
            let mut at = span;
            at.line = 2;
            let mut task = Task {
                name: "timer".into(),
                kind,
                gate: gate.then(|| number(11.0)),
                key: key.then(|| number(12.0)),
                timer: (ms, "tick".into(), at),
                options: vec![],
                span,
            };
            for (i, pair) in opts
                .split_whitespace()
                .collect::<Vec<_>>()
                .chunks(2)
                .enumerate()
            {
                let mut loc = span;
                loc.line = crate::pack::count(i) + 10;
                task.options.push((
                    pair[0].into(),
                    pair[1]
                        .parse()
                        .map(number)
                        .unwrap_or_else(|_| Expr::Ident(pair[1].into(), span)),
                    loc,
                ));
            }
            let mut p = Pack::default();
            p.actions(root);
            p.options(&task);
            let bits = match task.timer.0 {
                Expr::Number(n, _) => Some(n.to_bits()),
                _ => None,
            };
            let v = bits.unwrap_or(0);
            let args = [
                kind as u32,
                bits.is_some() as u32,
                u32::try_from(v & 0xffff_ffff).unwrap(),
                u32::try_from(v >> 32).unwrap(),
                gate as u32,
                key as u32,
            ];
            let mut l = Lowerer::new(root);
            match l.timers(&[task], &Scope::default()) {
                Ok(()) => {
                    let g = if !l.b.plan().timers[0].gated {
                        0
                    } else if l.b.constant(&Value::Bool(true)) == l.b.plan().timers[0].gate {
                        2
                    } else {
                        1
                    };
                    let t = &l.b.plan().timers[0];
                    packet(
                        2,
                        &p,
                        &args,
                        &[
                            0,
                            t.action.0,
                            if t.change {
                                3
                            } else if t.frame {
                                2
                            } else {
                                t.once as u32
                            },
                            t.interval_ms,
                            t.wait as u32,
                            t.max_ms,
                            t.tolerance_ms,
                            g,
                            t.keyed as u32,
                        ],
                        "",
                    );
                }
                Err(e) => {
                    let e = &e[0];
                    let status = match e.id {
                        "lower-change-task" => 1,
                        "lower-timer-literal" => 2,
                        "lower-timer-interval" => 3,
                        "lower-timer-wait" if e.span.line >= 10 => 4,
                        "lower-timer-wait" => 5,
                        _ => panic!(),
                    };
                    let mut want = vec![status];
                    if status == 4 {
                        want.push(e.span.line - 10)
                    }
                    packet(2, &p, &args, &want, &e.message)
                }
            }
        }
    }
    for mask in 0..8 {
        let mut q = Sequence {
            name: "beats".into(),
            gate: (mask & 1 != 0).then(|| number(10.0)),
            key: (mask & 2 != 0).then(|| number(11.0)),
            tracks: number(12.0),
            options: vec![],
            ended: (mask & 4 != 0).then(|| ("tick".into(), span)),
            span,
        };
        let mut p = Pack::default();
        p.actions(root);
        for (i, n) in ["clockOut", "from", "bpm", "clock", "countIn", "bpm"]
            .into_iter()
            .take(mask)
            .enumerate()
        {
            q.options.push((n.into(), number(13.0 + i as f64), span));
            let x = p.text(n);
            p.rows.extend(x);
        }
        let mut l = Lowerer::new(root);
        l.sequences(&[q], &Scope::default()).unwrap();
        let t = l.b.plan().sequences[0].clone();
        let mut want = vec![];
        let mut values: Vec<_> = (0..9)
            .map(|n| (n, Value::Number(10.0 + n as f64)))
            .collect();
        values.extend(
            [
                Value::Bool(true),
                Value::Number(120.0),
                Value::Number(0.0),
                Value::list(vec![]),
                Value::str(""),
            ]
            .into_iter()
            .enumerate()
            .map(|(i, v)| (u32::MAX - crate::pack::count(i), v)),
        );
        for code in [
            t.gate,
            t.key,
            t.tracks,
            t.bpm,
            t.from,
            t.count_in,
            t.clock,
            t.clock_out,
        ] {
            want.push(
                values
                    .iter()
                    .find(|(_, v)| l.b.constant(v) == code)
                    .unwrap()
                    .0,
            )
        }
        want.extend([
            t.ended.map_or(u32::MAX, |a| a.0),
            t.gated as u32,
            t.keyed as u32,
        ]);
        packet(3, &p, &[mask as u32], &want, "");
    }
}
