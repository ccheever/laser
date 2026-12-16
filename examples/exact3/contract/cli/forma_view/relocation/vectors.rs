fn index_fixture() -> contract::forma_params::AppParams {
    use contract_lower::params::ParamToken;
    use contract_syntax::{params::ComponentParam, Span};
    let mut app = contract::forma_params::AppParams::default();
    app.files = vec!["file\n0".into(), "file\"1".into()];
    for id in [1, 2] {
        app.packages.push(contract_syntax::DesignSource {
            path: "d".into(),
            home: "package.forma".into(),
            text: "".into(),
            source_id: id,
            bindable: false,
            package: None,
            root: None,
        });
    }
    for (i, (identity, token, full)) in [
        ("a#C", "param.a", "A.x"),
        ("b#D", "param.abc", "b#D.色"),
        ("a#b#C", "param.ab", "param.a"),
        ("no-separator", "param.a", "ignored"),
        ("#", "param.d", "line 268435460"),
        ("P", "param.", "prefix"),
    ]
    .into_iter()
    .enumerate()
    {
        let i = i as u32;
        let mut default_span = Span::at(10 + i, 2 + i, 7 + i, 0);
        default_span.source_id = i;
        let param = ComponentParam {
            name: "x".into(),
            kind: "color".into(),
            default: "red".into(),
            default_span,
            attrs: vec![],
            span: default_span,
        };
        app.tokens.push(ParamToken {
            token: token.into(),
            full: full.into(),
            identity: identity.into(),
            param,
            package: None,
            root: None,
        });
    }
    app
}
fn location_vectors() {
    let app = index_fixture();
    let mut d = exact_forma::Diagnostic {
        id: "form",
        line: 1,
        col: 42,
        message: String::new(),
    };
    for line in [
        0,
        1,
        268435455,
        268435456,
        268435461,
        269484032,
        270532607,
        270532608,
        536870911,
        536870912,
        536870913,
        536870914,
        536870915,
        536870916,
        536870917,
        u32::MAX,
    ] {
        d.line = line;
        d.message = "param.abc param.ab param.a param.miss line 269484036".into();
        vector(
            31,
            0,
            location_adapter::location("f", &d, &app),
            answers::located("f", &d, &app),
        );
    }
    for msg in [
        "",
        "param.",
        "param.a",
        "line 268435456",
        "line 268435455",
        "line 536870912",
        "param.d",
        "line 000269484036",
        "param.abcparam.a\nµ\"",
        "param.ab",
        "line 999999999999999999999999999999",
        "param.ab ".repeat(65).as_str(),
    ] {
        d.message = msg.into();
        vector(
            31,
            0,
            location_adapter::location("f", &d, &app),
            answers::located("f", &d, &app),
        );
    }
    let empty = contract::forma_params::AppParams::default();
    d.message = "param.a".into();
    d.line = 536870912;
    vector(
        31,
        0,
        location_adapter::location("f", &d, &empty),
        answers::located("f", &d, &empty),
    );
}
fn generate_locations(limit: usize) {
    let app = index_fixture();
    let mut seed = 468u64;
    for i in 0..limit {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let line = match i % 4 {
            0 => 536870912 + (seed % 7) as u32,
            1 => 268435456 + ((seed >> 32) % 3145728) as u32,
            2 => seed as u32,
            _ => 0,
        };
        let name = ["param.a", "param.abc", "param.", "param.ab", "param.d", ""]
            [(seed >> 32) as usize % 6];
        let d = exact_forma::Diagnostic {
            id: "forma",
            line,
            col: seed as u32,
            message: format!(
                "{}{} line {} {name}param.ab",
                char::from((i % 256) as u8),
                name,
                line
            ),
        };
        let f = "a.forma";
        assert_eq!(
            location_adapter::location(f, &d, &app).write(31, 0),
            answers::located(f, &d, &app)
        );
    }
    println!("{}", json!({"accepted":limit,"seed":468}));
}
