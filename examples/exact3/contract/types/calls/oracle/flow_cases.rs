use super::*;
use crate::{ComponentTypes, Types};
use contract_syntax::{Action, MatchPattern, Param, Stmt, StmtMatchArm, TypeExpr};
std::thread_local! {static EVENTS:std::cell::RefCell<Vec<(u32,usize,usize)>>=Default::default();}
pub fn mark(op: u32, s: &Stmt, arm: usize) {
    EVENTS.with(|e| e.borrow_mut().push((op, s as *const Stmt as usize, arm)))
}
fn words(data: &[u32]) -> Vec<u8> {
    data.iter().flat_map(|n| n.to_le_bytes()).collect()
}
pub fn flow(body: &[Stmt], sh: &Shapes, used: bool) {
    let (p, items) = input::flow(body, sh);
    let mut v = Vec::new();
    EVENTS.with(|events| {
        for (op, key, arm) in events.borrow_mut().drain(..) {
            let i = items
                .iter()
                .position(|&s| s as *const Stmt as usize == key)
                .unwrap();
            v.extend([op, i as u32, arm as u32])
        }
    });
    record("flow", &p, "", "", "", "", used as u32, &words(&v))
}
pub fn window(
    n: usize,
    params: usize,
    authored: usize,
    captures: usize,
    curried: usize,
    given: usize,
    from: usize,
) {
    let p = [
        0,
        n as u32,
        params as u32,
        authored as u32,
        captures as u32,
        curried as u32,
    ];
    let items = (0..given).take_while(|i| from + i < params).count();
    record(
        "refine",
        &p,
        "",
        "",
        "",
        "",
        1,
        &words(&[(n - given) as u32, from as u32, items as u32]),
    )
}
pub fn decision(q: &[u32], op: u32) {
    record("refine", q, "", "", "", "", op, &[])
}
pub fn refresh(n: usize, before: &[usize], after: &[usize]) {
    let mut p = vec![2, n as u32];
    p.extend(before.iter().map(|&k| k as u32));
    let bytes = after
        .iter()
        .flat_map(|&k| (k as u32).to_le_bytes())
        .collect::<Vec<_>>();
    record("refine", &p, "", "", "", "", 0, &bytes)
}
fn num() -> Expr {
    Expr::Number(2., site(1))
}
fn id(s: &str) -> Expr {
    Expr::Ident(s.into(), site(1))
}
fn call(n: &str, args: Vec<Expr>, authored: usize, curried: usize) -> Stmt {
    Stmt::Call {
        action: n.into(),
        args,
        body: vec![],
        authored,
        curried,
        binding: None,
        span: site(2),
    }
}
fn action(n: &str, body: Vec<Stmt>) -> Action {
    Action {
        name: n.into(),
        params: vec![],
        requires: vec![],
        body,
        span: site(1),
    }
}
fn simple(n: &str, x: Expr) -> Stmt {
    call(n, vec![x], 1, 0)
}
fn exercise(body: Vec<Stmt>, cap: usize, typed: bool, types: Vec<Ty>) {
    let mut c = Component::default();
    let mut a = action("take", vec![]);
    for j in 0..types.len() {
        let name = if j < cap {
            format!("@capture:{j}")
        } else {
            format!("p{j}")
        };
        a.params.push(Param {
            name,
            ty: typed.then(|| TypeExpr::Named("number".into(), site(1))),
            span: site(1),
        })
    }
    let mut b = action("take2", vec![]);
    b.params.push(Param {
        name: "p".into(),
        ty: None,
        span: site(1),
    });
    c.actions = vec![action("caller", body), a, b];
    let mut ct = ComponentTypes::default();
    ct.actions = vec![vec![], types, vec![Ty::Unknown]];
    let lib = Types {
        shapes: Shapes::default(),
        components: vec![],
    };
    crate::calls::refine(&c, &mut ct, &lib);
    #[cfg(not(record_vectors))]
    println!("refine {:?}", ct.actions);
}
pub fn run() {
    for n in 0..5 {
        for argc in 0..5 {
            for cap in 0..=n {
                exercise(
                    vec![call("take", vec![num(); argc], 1, 1)],
                    cap,
                    false,
                    vec![Ty::Unknown; n],
                )
            }
        }
    }
    let mut ts = types();
    ts.push(Ty::BoundedList(Box::new(Ty::Unknown), 3));
    for t in ts {
        for typed in [true, false] {
            exercise(
                vec![
                    simple("take", num()),
                    simple("take", Expr::List(vec![num()], site(1))),
                    simple("take", id("take2")),
                ],
                0,
                typed,
                vec![t.clone()],
            )
        }
    }
    let assign = Stmt::Let {
        name: "x".into(),
        expr: num(),
        span: site(1),
    };
    let mut a = simple("take", id("x"));
    if let Stmt::Call { body, .. } = &mut a {
        body.push(simple("take2", Expr::Bool(false, site(1))))
    }
    let arms = Stmt::MatchArms {
        subject: id("missing"),
        outcome: None,
        arms: (0..2)
            .map(|_| StmtMatchArm {
                pattern: MatchPattern::Wildcard,
                body: vec![a.clone()],
                span: site(3),
            })
            .collect(),
        span: site(1),
    };
    let m = Stmt::Match {
        subject: Expr::None(site(1)),
        some: ("y".into(), vec![simple("take2", id("y"))]),
        none: vec![a.clone(), arms],
        span: site(1),
    };
    let cond = Stmt::If {
        cond: Expr::Bool(true, site(2)),
        then: vec![assign, m],
        otherwise: vec![],
        span: site(1),
    };
    exercise(
        vec![simple("take2", num()), cond, simple("other", num()), a],
        0,
        false,
        vec![Ty::Unknown],
    );
    exercise(
        vec![Stmt::Refresh {
            target: "x".into(),
            span: site(2),
        }],
        0,
        false,
        vec![Ty::Number],
    )
}
