#[test]
fn design_origins() {
    let sources = [15, 16];
    let params = [crate::params::ParamToken {
        token: "p".into(),
        full: "p".into(),
        identity: "p".into(),
        package: None,
        root: None,
        param: contract_syntax::params::ComponentParam {
            name: "p".into(),
            kind: "length".into(),
            default: "3px".into(),
            default_span: Span::at(7, 2, 8, 31),
            attrs: vec![],
            span: Span::default(),
        },
    }];
    for (tag, payload, origin) in [
        (0, 9, Origin::File(9)),
        (
            1,
            2,
            Origin::Inline(vec![Span::at(1, 2, 4, 11), Span::at(2, 5, 9, 12)]),
        ),
        (1, 0, Origin::Inline(vec![])),
    ] {
        for line in [
            0,
            1,
            2,
            3,
            268435455,
            268435456,
            269484032,
            270532608,
            536870911,
            536870912,
            536870913,
            1073741823,
            1073741824,
            u32::MAX,
        ] {
            let v = token_span_in(&sources, &params, &origin, line, 21);
            println!(
                "DESIGN {}",
                serde_json::json!([
                    "origin",
                    tag,
                    payload,
                    line,
                    [v.source_id, v.line, v.col, v.end_col]
                ])
            );
        }
    }
}
