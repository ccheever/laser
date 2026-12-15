use crate::{holes as stock, other_holes as port, ComponentTypes, Sink, Ty, Types};
use contract_syntax::ast::vnext::{AssertDecl, AssertScenarioDecl, AssertStep};
use contract_syntax::{Action, Binding, Expr, ResourceDecl, Span, TypeExpr, UnOp};

macro_rules! convert {
    ($from:ty,$to:ty) => {
        impl From<$from> for $to {
            fn from(i: $from) -> Self {
                Self {
                    expected: i.expected,
                    context: i.context,
                    candidates: i.candidates,
                    in_scope: i.in_scope,
                }
            }
        }
    };
}
convert!(stock::HoleInfo, port::HoleInfo);
convert!(port::HoleInfo, stock::HoleInfo);

fn compare(s: &str) {
    assert_eq!(
        stock::HoleInfo::from_message(s),
        port::HoleInfo::from_message(s).map(Into::into),
        "input {s:?}"
    )
}
pub fn run() {
    let base = contract_syntax::parse("component App:\n  view:\n    text(\"x\")\n").unwrap();
    let mut seed = 0x16d2_ea0b_4918_b39eu64;
    let mut passed = 0;
    for i in 0..1_000_000 {
        seed = seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let key = format!("x{i}λ");
        let tokens = [
            "",
            "x",
            "(none)",
            ", ",
            "]: ",
            "\u{2003}",
            "β: α",
            "[T, U]",
            "«🥽»",
            "action(X, Y)",
            "\"a,b\"",
            "(A,(B,C))",
            ">)]",
            ":",
            "\t",
            "\0",
        ];
        let part = |shift: u32| tokens[((seed >> shift) & 15) as usize].to_string();
        let input = stock::HoleInfo {
            context: key.clone() + &part(4),
            expected: part(8),
            candidates: vec![part(12), part(16)],
            in_scope: vec![
                (part(20), part(24)),
                (key.clone(), part(28)),
                (part(32), part(36)),
            ],
        };
        let msg = input.format_message();
        assert_eq!(msg, port::HoleInfo::from(input).format_message());
        compare(&msg);
        let mut at = seed as usize % msg.len();
        while !msg.is_char_boundary(at) {
            at -= 1
        }
        let mut raw = msg.as_bytes().to_vec();
        raw.insert(at, i as u8);
        match std::str::from_utf8(&raw) {
            Ok(s) => compare(s),
            Err(_) => assert_eq!(
                crate::ho::ask(crate::ho::k::ct_holes_parse, &[], &raw, "", "", &[]),
                (0, Vec::new()),
                "bytes {raw:?}"
            ),
        }
        if i % 16384 == 0 {
            let n = if i == 0 { 65536 } else { 1 << (i / 16384 % 16) };
            let mut large = stock::HoleInfo::from_message(&msg).unwrap();
            large
                .in_scope
                .push(("\nx".into(), "(".repeat(n) + ",\n" + &")".repeat(n)));
            let diagnostic = large.format_message();
            assert_eq!(diagnostic, port::HoleInfo::from(large).format_message());
            compare(&diagnostic);
        }
        let mut changed = msg;
        if seed & 1 == 0 {
            changed.truncate(at)
        } else {
            changed.insert_str(at, &part(40))
        }
        compare(&changed);
        let mut f = base.clone();
        let span = Span::at(i + 1, 1, 1, 1);
        let h = Span::at(i + 1, 2, 1, 1);
        let number = Expr::Number(i as f64, span);
        let call = Expr::Call(
            ["min", "trim", "max", "floor", "round", &key][(seed % 6) as usize].into(),
            vec![Expr::Hole(h)],
            span,
        );
        let op = if seed & 2 == 0 { UnOp::Neg } else { UnOp::Not };
        f.components[0].states.push(Binding {
            name: key.clone(),
            expr: Expr::Unary(op, Box::new(call), span),
            span,
        });
        f.components[0].actions.push(Action {
            name: key.clone(),
            params: vec![],
            requires: vec![],
            body: vec![],
            span,
        });
        let ex = contract_syntax::expand(&f).unwrap();
        let mut child = base.components[0].clone();
        child.name = "C".into();
        child.resources.push(ResourceDecl {
            name: key.clone(),
            source: if seed & 4 == 0 {
                "feed"
            } else {
                "exactAccount"
            }
            .into(),
            identity: None,
            args: vec![],
            shape: TypeExpr::Named("number".into(), span),
            placeholder: None,
            each: None,
            pages: None,
            gate: None,
            keep: seed & 8 == 0,
            transient: false,
            span,
        });
        f.components.push(child);
        let vn = f.names.vnext_mut();
        vn.holes.push(h);
        if seed & 16 != 0 {
            vn.holes.push(span)
        }
        vn.asserts.push(AssertDecl {
            lhs: number.clone(),
            rhs: (seed & 32 != 0).then(|| Expr::Bool(true, span)),
            span,
        });
        vn.assert_scenarios.push(AssertScenarioDecl {
            component: "App".into(),
            args: vec![],
            steps: vec![AssertStep::Do {
                action: key.clone(),
                args: vec![number; ((seed >> 6) % 4) as usize],
                span,
            }],
            span,
        });
        let mut t = Types::default();
        let mut ct = ComponentTypes::default();
        ct.name = "App".into();
        ct.slots.push(if seed & 64 == 0 {
            Ty::String
        } else {
            Ty::Number
        });
        ct.actions
            .push(vec![Ty::Number; ((seed >> 8) % 4) as usize]);
        t.components.push(ct);
        if seed & 128 != 0 {
            t.shapes.route_components.insert("C".into());
        }
        let mut other = t.clone();
        let mut a = Sink::default();
        let mut b = Sink::default();
        crate::vnext::check_children(&f, &mut t, &mut a);
        crate::other_vnext::check_children(&f, &mut other, &mut b);
        crate::vnext::check_file(&f, &t, &ex, &mut a);
        crate::other_vnext::check_file(&f, &other, &ex, &mut b);
        assert_eq!(a.holes, b.holes, "{i}");
        let rows = |s: Sink| {
            s.errors
                .into_iter()
                .map(|e| (e.id, e.span, e.message))
                .collect::<Vec<_>>()
        };
        assert_eq!(rows(a), rows(b), "{i}");
        assert_eq!(
            stock::generated_probe(&f, &t, &key, seed),
            port::generated_probe(&f, &other, &key, seed)
        );
        let missing = crate::ho::k::missing();
        assert!(missing.is_empty(), "{i} {missing:?}");
        passed += 1;
    }
    println!("{passed}")
}
