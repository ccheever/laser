use contract_syntax::*;
pub fn cases() {
    super::json(&[], &[]);
    let span = Span::point(u32::MAX, 1);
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
