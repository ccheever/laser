// Supplemental observations of crate-private operations. Compiled only in
// disposable trees, separately from the stock test binaries.
use crate::{Lowerer, cx::LowerCx, icons};
use contract_syntax::{Expr, Span, TemplatePart};

#[test]
fn asset_private() {
    let root = std::env::temp_dir().join("asset-private");
    std::fs::create_dir_all(root.join("linux")).unwrap();
    std::fs::write(root.join("linux/Cargo.toml"), "").unwrap();
    for n in [0, 125, 126, 127, 128, 129, 200, 1000] {
        let mut value = serde_json::json!(1);
        for _ in 0..n {
            value = serde_json::Value::Array(vec![value]);
        }
        let mut app = serde_json::json!({"host":{"web":{}}});
        app["extra"] = value;
        let raw = format!(
            r#"{{"host":{{"web":{{}}}},"extra":{}1{}}}"#,
            "[".repeat(n),
            "]".repeat(n)
        );
        std::fs::write(root.join("app.json"), raw).unwrap();
        for dir in [None, Some(root.as_path())] {
            println!(
                "OBS {n} {:?} {:?}",
                icons::targets(dir, Some(&app)),
                icons::targets(dir, None)
            );
        }
        let mut nested = app["extra"].take();
        while let Some(children) = nested.as_array_mut() {
            nested = children.pop().unwrap();
        }
    }
    for value in [
        serde_json::json!({"host":{"we\"b":0,"":false},"deploy":{"store":{"😀":1},"binaries":{"w\n":null}}}),
        serde_json::json!(null),
        serde_json::json!([]),
    ] {
        println!("OBS keys {:?}", icons::targets(Some(&root), Some(&value)));
    }
    let mut cx = LowerCx::default();
    let app = serde_json::json!({"host":{"web":{}}});
    icons::clear(&mut cx, icons::targets(None, Some(&app)));
    let declarations = [1, 2, 3].map(|line| exact_forma::Icon {
        name: format!("test{line}"),
        sf: Some(if line == 3 { "info" } else { "star" }.into()),
        svg: None,
        material: None,
        line,
        written: line,
        col: 1,
    });
    let errors = icons::declare(
        &mut cx,
        &declarations,
        &|_| icons::Home {
            root: None,
            package: None,
        },
        &|_, _| Span::default(),
        &|n| n == "test2",
    );
    println!("OBS declarations {errors:?} {:?}", icons::kept(&cx));
    for target in icons::shipped(&cx) {
        println!("OBS target {}", target.described());
    }
    icons::mark_refused(&mut cx, ["bad".to_string()]);
    for name in [
        "test1",
        "test1",
        "bad",
        "sf/star",
        "linux",
        "android",
        "checkmark",
        "info",
        "test3",
    ] {
        icons::used(&mut cx, name);
        println!(
            "OBS {name} {:?} {:?} {:?} {} {:?}",
            icons::named(&cx, name),
            icons::without(name),
            icons::role_or_accessory(&cx, name),
            icons::is_refused(&cx, name),
            icons::kept(&cx)
        );
    }
    icons::computed(&mut cx);
    println!("OBS computed {:?}", icons::kept(&cx));
    let expr = Expr::Template(vec![TemplatePart::Text("mono".into())], Span::default());
    println!("OBS template {}", Lowerer::literal_family_arms(&expr));
    for values in [
        None,
        Some(vec![]),
        Some(vec!["First, serif".to_owned(), "Second, Third".to_owned()]),
    ] {
        let attr = contract_syntax::Attr {
            name: "font-family".into(),
            value: Expr::Str("Literal".into(), Span::default()),
            span: Span::default(),
            written: true,
        };
        let uses = crate::fonts::font_uses(
            &[attr],
            |_| values.clone().map(|v| (exact_forma::Kind::Length, v)),
            |s| Some(s.to_string()),
        )
        .unwrap();
        println!(
            "OBS tuple {:?}",
            uses.iter().map(|u| (&u.font, u.italic)).collect::<Vec<_>>()
        );
    }

    let s = Span::at(3, 7, 11, 23);
    let ident = || Box::new(Expr::Ident("x".into(), s));
    let expr = Expr::Let {
        name: "x".into(),
        value: Box::new(Expr::Template(vec![TemplatePart::Text(" Body ".into())], s)),
        body: Box::new(Expr::Ternary(Box::new(Expr::None(s)), ident(), ident(), s)),
        span: s,
    };
    let a = contract_syntax::Attr {
        name: "font-family".into(),
        value: expr,
        span: s,
        written: true,
    };
    cx.measures.push((
        "Body".into(),
        exact_forma::Kind::Family,
        vec!["First, serif".into(), "Second".into()],
    ));
    let declared = std::collections::BTreeMap::from([(
        "first".into(),
        crate::DeclaredFont {
            stack: exact_plan::StacksId(91),
            faces: vec![(650, true)],
        },
    )]);
    let hits = crate::fonts::font_use(&cx, &declared, &[a]).unwrap();
    println!(
        "OBS repeated {:?}",
        hits.iter()
            .map(|u| (u.font.stack.0, &u.font.faces))
            .collect::<Vec<_>>()
    );
}
