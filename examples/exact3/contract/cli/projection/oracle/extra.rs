use contract_syntax::*;
pub fn cases() {
    super::json(&[], &[]);
    let span = Span::point(u32::MAX, 1);
    debug_cases(span);
    super::json(
        &[TestDecl {
            name: "binary".into(),
            hosts: vec![],
            span,
            steps: vec![Step::ExpectState {
                name: "x".into(),
                comparison: StateComparison::Equal,
                value: Expr::Binary(
                    BinOp::Add,
                    Box::new(Expr::None(span)),
                    Box::new(Expr::None(span)),
                    span,
                ),
                span,
            }],
        }],
        &[],
    );
    let mut steps = vec![
        Step::At {
            location: "here".into(),
            span,
        },
        Step::Authorize { cancel: true, span },
        Step::AnswerFetch {
            prefix: "a".into(),
            method: None,
            status: 65535,
            body: "\x08\x0c\r\t🚆".into(),
            headers: vec![("A\n".into(), "\x00".into())],
            span,
        },
        Step::Rotate {
            orientation: "portrait".into(),
            span,
        },
        Step::Fold {
            degrees: -0.0,
            span,
        },
        Step::AwaitKeyboard {
            overlap: false,
            span,
        },
        Step::ExpectWakelock { held: true, span },
        Step::ExpectLayout {
            target: "t".into(),
            dimension: "x".into(),
            comparison: StateComparison::Equal,
            value: LayoutOperand::Points(-1.0),
            tolerance: None,
            span,
        },
        Step::ExpectLayout {
            target: "t".into(),
            dimension: "y".into(),
            comparison: StateComparison::AtLeast,
            value: LayoutOperand::BoxMeasure {
                target: "z".into(),
                dimension: "a".into(),
                offset: Some(0.125),
            },
            tolerance: Some(1.5),
            span,
        },
        Step::ExpectMediaSession {
            field: "a".into(),
            value: None,
            span,
        },
        Step::ExpectMediaSessionAction {
            action: "b".into(),
            present: false,
            span,
        },
        Step::ExpectSound {
            src: "c".into(),
            present: true,
            at: Some(1.0),
            gain: Some(2.0),
            ends: Some(3.0),
            playback_rate: Some(4.0),
            pan: Some(5.0),
            by: Some("me".into()),
            span,
        },
        Step::ExpectRequest {
            method: "GET".into(),
            url: "/".into(),
            body: None,
            span,
        },
        Step::ExpectNoRequests { span },
        Step::ExpectNoFailures { span },
    ];
    for step in [
        MidiStep::Tap {
            input: "d".into(),
            data: vec![0, 127, 255],
        },
        MidiStep::TapClock {
            input: "e".into(),
            bpm: 100.0,
            ms: 2.0,
        },
        MidiStep::Expect {
            output: "o".into(),
            data: vec![99],
            present: true,
            at: Some(0.0),
        },
        MidiStep::Prefer {
            state: None,
            inputs: Some(vec![]),
            outputs: Some(vec!["x".into()]),
        },
    ] {
        steps.push(Step::Midi { step, span })
    }
    for form in [
        TapForm::MediaSession {
            action: "a".into(),
            seconds: Some(3.0),
        },
        TapForm::Contextmenu,
        TapForm::Hover,
    ] {
        steps.push(Step::Tap {
            target: "b".into(),
            form,
            modifiers: "a".into(),
            span,
        })
    }
    super::json(
        &[TestDecl {
            name: "edge".into(),
            hosts: vec![],
            steps,
            span,
        }],
        &[],
    );
    use PropertyTest as T;
    use PropertyValue as V;
    let values = vec![
        V::Number(-3.0),
        V::String("x".into()),
        V::Bool(true),
        V::None,
        V::Some,
        V::EmptyList,
    ];
    let mut lines = vec![];
    for test in [
        T::Equal(V::Some),
        T::Old,
        T::Add(2.0),
        T::Subtract(3.0),
        T::NotOld,
        T::In(values.clone()),
        T::AtLeast(4.0),
        T::AtMost(5.0),
        T::Whole,
        T::Stays(V::None),
    ] {
        lines.push(PropertyLine {
            span,
            form: PropertyForm::Hold {
                name: "x".into(),
                test,
            },
        })
    }
    for form in [
        PropertyForm::OnlyWrites(vec!["a".into(), "b".into()]),
        PropertyForm::Command {
            name: "q".into(),
            args: values,
        },
        PropertyForm::Expr(Expr::Str("é".into(), span)),
    ] {
        lines.push(PropertyLine { span, form })
    }
    let props = [
        PropertyKind::Always,
        PropertyKind::After("press".into()),
        PropertyKind::Clock,
        PropertyKind::NeverRefuses,
    ]
    .into_iter()
    .map(|kind| PropertyDecl {
        span,
        kind,
        name: "p".into(),
        lines: std::mem::take(&mut lines),
    })
    .collect::<Vec<_>>();
    super::json(&[], &props)
}

fn debug_cases(span: Span) {
    use Expr as E;
    let node = || Box::new(E::None(span));
    let mut expressions = vec![
        E::Str(
            (0..=127)
                .map(char::from)
                .chain("水🌱\u{301}\u{200d}".chars())
                .collect(),
            span,
        ),
        E::Template(
            vec![TemplatePart::Text("t".into()), TemplatePart::Expr(*node())],
            span,
        ),
        E::Bool(false, span),
        E::List(vec![*node(), E::Hole(span)], span),
        E::Some(node(), span),
        E::Ident("name".into(), span),
        E::Member(node(), "x".into(), span),
        E::RecordUpdate {
            base: node(),
            fields: vec![E::NamedArg("k".into(), node(), span)],
            span,
        },
        E::Call("func".into(), vec![], span),
        E::Unary(UnOp::Not, node(), span),
        E::Unary(UnOp::Neg, node(), span),
        E::Ternary(node(), node(), node(), span),
        E::Match {
            subject: node(),
            var: "it".into(),
            some: node(),
            none: node(),
            span,
        },
        E::ParseId {
            entity: "id".into(),
            carrier: IdCarrier::Number,
            expr: node(),
            span,
        },
        E::EnumVariant {
            enum_name: "T".into(),
            variant: "A".into(),
            args: vec![*node()],
            span,
        },
        E::EnumMatch {
            subject: node(),
            outcome: None,
            arms: vec![],
            span,
        },
        E::Arrow {
            params: vec!["x".into(), "y".into()],
            body: node(),
            span,
        },
        E::Let {
            name: "x".into(),
            value: node(),
            body: node(),
            span,
        },
    ];
    for gate in [None, Some(node())] {
        let arms = [
            MatchPattern::Wildcard,
            MatchPattern::StrLits(vec!["x".into()]),
            MatchPattern::Variant {
                qualifier: gate.as_ref().map(|_| "T".into()),
                variant: "A".into(),
                bindings: vec![],
            },
        ]
        .into_iter()
        .map(|pattern| EnumMatchArm {
            pattern,
            body: *node(),
            span,
        })
        .collect();
        expressions.push(E::EnumMatch {
            subject: node(),
            outcome: Some(Box::new(OutcomeSubject {
                name: "q".into(),
                is_mutation: true,
                gate,
            })),
            arms,
            span,
        });
    }
    for variant in [
        OutcomeVariant::Ok,
        OutcomeVariant::Pending,
        OutcomeVariant::Failed,
        OutcomeVariant::Idle,
    ] {
        expressions.push(E::OutcomeIs {
            subject: node(),
            variant,
            span,
        })
    }
    use BinOp::*;
    for op in [Add, Sub, Mul, Div, Rem, Eq, Ne, Lt, Le, Gt, Ge, And, Or] {
        expressions.push(E::Binary(op, node(), node(), span))
    }
    use TypeExpr as T;
    for ty in [
        T::Enum(vec!["a".into()], span),
        T::Id("N".into(), IdCarrier::String, span),
        T::Named("n".into(), span),
        T::Option(Box::new(T::Infer(span)), span),
        T::List(Box::new(T::Infer(span)), span),
        T::BoundedList(Box::new(T::Infer(span)), 5.try_into().unwrap(), span),
        T::Action(None, span),
        T::Action(Some(vec![T::Infer(span)]), span),
    ] {
        expressions.push(E::Typed(node(), ty, span))
    }
    for n in [
        0.0,
        -0.0,
        0.0001,
        0.00001,
        1.5,
        -1.0,
        1.0e15,
        1.0e16,
        f64::from_bits(1),
        f64::MAX,
        f64::INFINITY,
        f64::NAN,
    ] {
        expressions.push(E::Number(n, span))
    }
    for items in expressions.chunks(5) {
        let lines = items
            .iter()
            .cloned()
            .map(|x| PropertyLine {
                span,
                form: PropertyForm::Expr(x),
            })
            .collect();
        super::json(
            &[],
            &[PropertyDecl {
                kind: PropertyKind::Always,
                span,
                name: "expr".into(),
                lines,
            }],
        );
    }
}
