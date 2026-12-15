fn parameter_cases() {
    use contract_syntax::params::ComponentParam;
    use exact_forma::{At, Design, Token};
    fn pair(bytes: &mut Vec<u8>, key: &str, value: Option<&str>) {
        bytes.extend((key.len() as u32).to_le_bytes());
        bytes.extend(value.map_or(u32::MAX, |v| v.len() as u32).to_le_bytes());
        bytes.extend(key.as_bytes());
        bytes.extend(value.unwrap_or("").as_bytes());
    }
    let package = "lib";
    let id = "lib/cards#Card";
    let mut file = contract_syntax::parse("component Card:\n  view\n    text \"Card\"\n").unwrap();
    file.library.push(id.into());
    file.library_packages.push(package.into());
    file.components[0].params.identity = Some(id.into());
    let mut exports = vec![];
    let mut packages = vec![];
    pair(&mut exports, id, Some(""));
    pair(&mut packages, package, Some(""));
    let decl = params::ParamToken {
        token: "param.f123.Card.gap".into(),
        full: format!("{id}.gap"),
        identity: id.into(),
        param: ComponentParam {
            name: "gap".into(),
            kind: "length".into(),
            default: "space.md".into(),
            default_span: Span::default(),
            span: Span::default(),
            attrs: vec![],
        },
        package: Some(package.into()),
        root: None,
    };
    for (ambiguous, exported) in [(false, true), (true, true), (false, false)] {
        if !exported {
            file.components.truncate(1);
            file.library.clear();
            exports.clear();
        }
        if ambiguous {
            let mut other = file.components[0].clone();
            other.params.identity = Some("app#Card".into());
            file.components.push(other);
        }
        let identities = params::identities(&file);
        let params = std::slice::from_ref(&decl);
        let mut data = vec![];
        pair(&mut data, &decl.full, Some(&decl.token));
        for name in &identities {
            pair(&mut data, name, None);
        }
        for name in [
            "Card.gap",
            "Card.gone",
            "Card",
            "lib/cards#Card.gap",
            "lib/cards#Card.gone",
            "lib/",
            "lib",
            "lib2/cards#Card.gap",
            "x#Card.gap",
            "app#Card.gap",
            "card.gap",
            "lib/Card.gap",
            "Card.gap.extra",
            "Card.",
        ] {
            let at = |s: &str| At {
                value: s.to_owned(),
                line: 9,
                col: 4,
            };
            let mut design = Design::default();
            design.params.push(Token {
                name: at(name),
                value: at("4px"),
                kind: None,
                whens: vec![],
                meta: vec![],
            });
            let denied = param_lines(&design, params, &identities, &file);
            let warnings = unknown_params(&design, params, &file, 1);
            assert!(denied.len() + warnings.len() <= 1);
            let (kind, message) = if let Some((line, col, e)) = denied.first() {
                assert_eq!((*line, *col), (9, 4));
                (
                    match e.id {
                        "forma-package-unknown" => 1,
                        "forma-param-short-library" => 2,
                        other => panic!("{other}"),
                    },
                    e.message.as_str(),
                )
            } else if let Some(e) = warnings.first() {
                assert_eq!(
                    (e.span.line, e.span.col, e.id),
                    (9, 4, "forma-param-unknown")
                );
                (3, e.message.as_str())
            } else {
                (0, "")
            };
            println!("parameter\t{data:?}\t{name}\t{packages:?}\t{exports:?}\t{kind}\t{message:?}");
        }
    }
}
