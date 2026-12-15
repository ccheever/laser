use super::*;
use contract_syntax::{Binding, Expanded, Instance, MutationDecl, Owner, TypeExpr};
fn id(n: &str) -> Expr {
    Expr::Ident(n.into(), site(1))
}
fn binding(n: &str, x: Expr, i: u32) -> Binding {
    Binding {
        name: n.into(),
        expr: x,
        span: site(i),
    }
}
fn observe(ex: &Expanded) {
    let mut x = input::Tape::requests(ex);
    for e in tasks::starts_from_request(ex) {
        assert_eq!(e.id, "type-state-reads-request");
        let k = if let Some(i) = ex.root.states.iter().position(|s| s.span == e.span) {
            1 + 2 * i as u32
        } else {
            2 + 2 * ex
                .state_instances
                .iter()
                .position(|&j| ex.instances[j as usize].span == Some(e.span))
                .unwrap() as u32
        };
        assert!((k - 1) / 2 >= x.p[0]);
        record("request", &x.p, &x.a, "", "", "", k, e.message.as_bytes());
        x.p[0] = (k - 1) / 2 + 1;
    }
    record("request", &x.p, &x.a, "", "", "", 0, &[])
}
fn mutation(name: &str) -> MutationDecl {
    MutationDecl {
        name: name.into(),
        shape: TypeExpr::Named("M".into(), site(2)),
        mode: Default::default(),
        refreshes: vec![],
        then: None,
        span: site(2),
    }
}
pub fn run() {
    let mut ex = Expanded::default();
    observe(&ex);
    let group = Owner::Instance;
    ex.instances = ["Parent", "A", "B"]
        .into_iter()
        .enumerate()
        .map(|(j, n)| Instance {
            component: n.into(),
            parent: None,
            span: if j == 1 { Some(site(64)) } else { None },
        })
        .collect();
    ex.root.states = vec![
        binding("a#12", id("r#5"), 10),
        binding("b", Expr::List(vec![id("r#5"), id("q")], site(9)), 11),
    ];
    ex.requests.insert("r#5".into(), (group, 0));
    observe(&ex);
    ex.owners = vec![group, group];
    observe(&ex);
    ex.state_instances = vec![1];
    observe(&ex);
    ex.state_instances.push(2);
    observe(&ex);
    ex.requests.insert("q".into(), (group, 0));
    observe(&ex);
    ex.root.mutations.push(mutation("r"));
    observe(&ex);
    ex.root.mutations.push(mutation("r#5"));
    observe(&ex);
    ex.root.mutations.push(mutation("q"));
    observe(&ex);
    ex.requests.remove("q");
    for owner in [
        Owner::Root,
        group,
        Owner::Arm { tag: 9, arm: 0 },
        Owner::Arm { tag: 8, arm: 0 },
        Owner::Arm { tag: 9, arm: 1 },
    ] {
        for req in [
            Owner::Root,
            group,
            Owner::Arm { tag: 9, arm: 0 },
            Owner::Arm { tag: 9, arm: 1 },
        ] {
            for i in 0..3 {
                ex.owners = vec![owner, owner];
                ex.requests.insert("r#5".into(), (req, i));
                observe(&ex)
            }
        }
    }
    ex.owners = vec![group, group];
    ex.requests.insert("r#5".into(), (group, 0));
    ex.root.states[0].expr = Expr::List(
        vec![Expr::Str("r#5".into(), site(1)), id("x"), id("x"), id("y")],
        site(4),
    );
    ex.root.states[1].expr = id("a");
    ex.root.derives = vec![
        binding("a", id("b"), 30),
        binding("b", id("a"), 31),
        binding("x", id("x"), 32),
        binding("y", id("a"), 33),
    ];
    observe(&ex);
    ex.root.derives.push(binding("b", id("r#5"), 34));
    observe(&ex);
    ex.root.derives[1].expr = Expr::List(vec![id("a"), id("r#5")], site(7));
    observe(&ex);
    ex.root.derives.clear();
    for n in 0..40 {
        let from = if n == 0 {
            "a".to_owned()
        } else {
            format!("n{n}")
        };
        ex.root
            .derives
            .push(binding(&from, id(&format!("n{}", n + 1)), 40 + n))
    }
    observe(&ex);
    ex.root.derives.last_mut().unwrap().expr = id("r#5");
    observe(&ex);
}
