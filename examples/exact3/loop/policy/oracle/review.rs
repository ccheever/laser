// Fresh answers from the original private methods on every differential run.
fn review() {
    use serde_json::json;
    let main = original();
    for file in [
        "copied/a.toml",
        "copied//a.toml",
        "copied/.toml",
        "copied/a/b.toml",
    ] {
        println!(
            "{}",
            json!(["owners", ["shared", &main, file, main.shared_file(file)]])
        );
    }
    let mut permission = |kind: &str, file: &str, a: String, b: String| {
        let reads = [Ok(a), Ok(b)];
        let answer = main.authorize(
            file,
            reads.clone(),
            Some(&main),
            || unreachable!(),
            |_, _| unreachable!(),
        );
        println!(
            "{}",
            json!([
                kind,
                [
                    "auth",
                    &main,
                    &main,
                    file,
                    [&reads[0], &reads[1], &Ok::<_, String>("")],
                    false,
                    [],
                    answer
                ]
            ])
        );
    };
    for path in ["//", "/", "leaf", "leaf/n///", "leaf/", ""] {
        let doc = format!("check='c'\npaths=['{path}']");
        permission("unit", "loop/tables/units/u.toml", doc.clone(), doc);
    }
    for indent in ["", " ", "\t"] {
        let doc = format!("{indent}[[owner]]\npath='leaf'\nowner='one'\n");
        permission("changes", "owners.toml", doc.clone(), doc.clone());
        permission(
            "changes",
            "owners.toml",
            doc.clone(),
            doc.trim_start().to_owned(),
        );
    }
    let revision = |a: &str, b: &str, inputs: tree::Inputs, c: &[&str]| {
        let changed: Vec<String> = c.iter().map(|s| s.to_string()).collect();
        let answer = stock_pieces::check_transition_with_changed(a, b, "", &inputs, &changed);
        let files: Vec<_> = inputs
            .iter()
            .map(|(k, v)| (k, &v.data, v.link.as_ref().map(|x| &x.1)))
            .collect();
        println!(
            "{}",
            json!(["transition", ["revision", a, b, "", files, changed, answer]])
        );
    };
    for suffix in ["", "\\u0000", "\\u0001", "\\u0002", "\\u0000\\u0001\\u0002"] {
        let old = format!("[[piece]]\npath=\"leaf{suffix}\"\nceiling=10\ngrow=[[-4,'trim']]\n");
        let next = old.split("grow=").next().unwrap();
        revision(&old, next, tree::Inputs::new(), &[]);
    }
    for names in [
        vec!["leaf", "/next"],
        vec!["leaf/x"],
        vec!["lea"],
        vec!["leaf"],
        vec!["leafx"],
    ] {
        revision(PIECE, "", tree::Inputs::new(), &names);
    }
    for blob in [
        Ok(b"one\ntwo\n".to_vec()),
        Err("cannot read middle".to_owned()),
        Ok(vec![0xff]),
    ] {
        let input = |data, link: Option<&str>| tree::Input {
            data,
            link: link.map(|name| ("link".into(), name.to_owned())),
        };
        let files = [
            ("leaf/a.rs".into(), input(Ok(vec![]), Some("middle"))),
            ("middle".into(), input(blob, Some("last"))),
            (
                "last".into(),
                input(Err("must not follow twice".into()), None),
            ),
        ]
        .into();
        revision(&PIECE.replace("1", "3"), PIECE, files, &[]);
    }
    for doc in [
        r#"owner=[["/\u000f","o"]]"#,
        r#"owner=[["/\u0010","o"]]"#,
        r#"owner=[["/\u0020","o"]]"#,
        "owner=[[],['x']]",
        "owner=[['x'],[]]",
        "owner=[['x','o'],['y','p']]",
    ] {
        println!(
            "{}",
            json!(["owners", ["parse", doc, stock_owners::Owners::parse(doc)]])
        );
    }
}
