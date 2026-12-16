fn match_frames(l: &mut Lowerer<'_>, scope: &contract_types::Scope) {
    use crate::match_view::{ArmBindingSource as A, MatchSubject as S};
    use contract_syntax::ast::vnext::MatchPattern;
    use contract_syntax::ViewMatchArm;
    use contract_types::{Ref, Ty};
    let span = Span::default();
    for (tag, subject) in [
        S::Resource {
            index: 7,
            ok_ty: Ty::Number,
            gate: None,
        },
        S::Mutation {
            index: 7,
            ok_ty: Ty::Number,
        },
        S::TaggedEnum {
            name: "Unregistered".into(),
        },
        S::StringEnum,
    ]
    .iter()
    .enumerate()
    {
        for variant in ["Ok", "Failed", "Pending"] {
            for names in [vec![], vec!["x"], vec!["_", "y"], vec!["x", "y"]] {
                let mut stream = Stream::new();
                for name in &names {
                    stream.push(name, &Expr::Ident(String::new(), span))
                }
                let pattern = MatchPattern::Variant {
                    qualifier: None,
                    variant: variant.into(),
                    bindings: names.iter().map(|s| s.to_string()).collect(),
                };
                let rows = match_view::resolve_arm_bindings(l, subject, &pattern, span).unwrap();
                let mut expected = vec![];
                for (name, t, source) in rows {
                    let ordinal = names.iter().position(|v| *v == name).unwrap();
                    let (kind, payload) = match source {
                        A::Subject => (0, u32::MAX),
                        A::MutationOk(n) => (1, u32::try_from(n).unwrap()),
                        A::ResourceFailure(n) => (2, u32::try_from(n).unwrap()),
                        A::MutationFailure(n) => (3, u32::try_from(n).unwrap()),
                        A::EnumField(_) => unreachable!(),
                    };
                    assert_eq!(
                        t,
                        if kind < 2 {
                            Ty::Number
                        } else {
                            Ty::Record("Failure".into())
                        }
                    );
                    expected.extend([u32::try_from(ordinal).unwrap(), kind, payload, u32::MAX]);
                }
                answer(
                    "resolution",
                    format!(
                        "cl_attributes_resolution(kind:{tag},variant:{},names:{},expected:{})",
                        lit(variant),
                        lit(stream.data),
                        words(&expected)
                    ),
                );
            }
        }
    }
    let old = std::mem::replace(&mut l.b, PlanBuilder::new(0, 0));
    let old_sites = l.sites.take();
    let mut scoped = scope.clone();
    scoped.push(vec![("attr_probe".into(), Ref::Slot(0), Ty::String)]);
    let expr = Expr::Ident("attr_probe".into(), span);
    for n in 0..=9 {
        let start = l.b.plan().regions.len();
        let base = l.b.plan().arms.len();
        let arms = vec![
            ViewMatchArm {
                pattern: MatchPattern::Wildcard,
                body: vec![],
                span
            };
            n
        ];
        let tag = 12345 + u32::try_from(n).unwrap();
        l.lower_match_arms(
            tag, &expr, None, &arms, span, None, None, 19, &scoped, 0, None,
        )
        .unwrap();
        let mut observed = vec![];
        for region in &l.b.plan().regions[start..] {
            let parent = region.arm.map_or(u32::MAX, |id| id.0 - u32::try_from(base).unwrap());
            let owner = |i: u32| {
                (0..n)
                    .find(|j| {
                        l.arm_scopes
                            .get(&(tag, u8::try_from(*j).unwrap()))
                            .is_some_and(|(id, _)| id.0 == i)
                    })
                    .map_or(u32::MAX, |j| u32::try_from(j).unwrap())
            };
            observed.extend([
                parent,
                region.order,
                owner(region.arms.start),
                owner(region.arms.start + 1),
            ]);
        }
        for i in 0..n {
            l.arm_scopes.remove(&(tag, u8::try_from(i).unwrap()));
        }
        answer(
            "chain",
            format!(
                "cl_attributes_chain(arms:{n},expected:{})",
                words(&observed)
            ),
        );
    }
    l.sites = old_sites;
    l.b = old;
}

#[test]
fn scoped_reads() {
    let span = Span::default();
    let id = |name: &str| Expr::Ident(name.into(), span);
    for outer in ["v", "other"] {
        for inner in ["v", "other"] {
            for name in ["v", "other", "missing"] {
                let mut child = el("view", 2);
                if let Node::Element { positional, .. } = &mut child {
                    positional.push(Expr::Let {
                        name: inner.into(),
                        value: Box::new(id("v")),
                        body: Box::new(id("other")),
                        span,
                    });
                    positional.push(id("v"));
                }
                let tree = vec![
                    Node::Let {
                        name: outer.into(),
                        value: id("v"),
                        body: vec![child.clone()],
                        span,
                    },
                    child,
                ];
                let s = crate::attribute_projection::read_input(&tree);
                let count = match_view::attribute_reads(&tree, name);
                answer(
                    "reads",
                    format!(
                        "cl_attributes_read_case(events:{},name:{},n:{count})",
                        lit(s.data),
                        lit(name)
                    ),
                );
            }
        }
    }
}
