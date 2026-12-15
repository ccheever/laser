#[test]
fn capture_fe_import() {
    let mut rows = Vec::new();
    for i in 0..81 {
        let mut request = json!({});
        let mut code = i;
        for key in ["marks", "source", "sources", "baseline"] {
            request[key] = [Value::Null, json!([]), json!("x")][code % 3].clone();
            code /= 3;
        }
        rows.push((
            "marks",
            mark_tags(&request).map(|x| x as u8).to_vec(),
            marks_only(&request).to_string(),
        ));
    }
    for full in [true, false] {
        let when = if full {
            vec![("a".into(), "A".into()), ("b".into(), "B".into())]
        } else {
            vec![]
        };
        let name = "x.ß".to_string();
        let value = "q\"\n\\\u{0}y".to_string();
        let opt = full.then(|| "".to_string());
        for op in [
            Op::SetDial {
                name: name.clone(),
                value: value.clone(),
            },
            Op::SetToken {
                name: name.clone(),
                when: when.clone(),
                value: value.clone(),
                at: Some(2),
                comment: opt.clone(),
            },
            Op::UnsetTokenWhen {
                name: name.clone(),
                when: when.clone(),
            },
            Op::AddToken {
                name: name.clone(),
                kind: opt.clone(),
                value: value.clone(),
                meta: if full {
                    vec!["one".into(), "two".into()]
                } else {
                    vec![]
                },
                whens: if full {
                    vec![
                        (when.clone(), value.clone(), None),
                        (vec![], value.clone(), opt.clone()),
                    ]
                } else {
                    vec![]
                },
                comment: opt.clone(),
                before: opt.clone(),
            },
            Op::RenameToken {
                from: name.clone(),
                to: value.clone(),
            },
            Op::RemoveToken { name: name.clone() },
            Op::SetParam {
                name: name.clone(),
                when: when.clone(),
                value: value.clone(),
                respell: None,
            },
            Op::UnsetParam {
                name: name.clone(),
                when: when.clone(),
                respell: None,
            },
            Op::AddAxisValue {
                axis: name.clone(),
                value: value.clone(),
                before: opt.clone(),
            },
            Op::RemoveAxisValue {
                axis: name.clone(),
                value: value.clone(),
            },
            Op::AddAxis {
                name: name.clone(),
                values: vec![name.clone(), value.clone()],
                under_dark: full,
            },
            Op::Restore {
                line: 1,
                remove: 0,
                lines: vec![],
                newline: false,
            },
        ] {
            rows.push(("op_json", operation(&op), op_json(&op).to_string()));
        }
    }
    crate::fe::save("import.json", rows);
}

#[test]
fn capture_fe_plan() {
    let mut rows = Vec::new();
    let pair = json!({"name":"theme.css","text":""});
    let many = vec![pair.clone(); 256];
    for req in [
        json!(null),
        json!({"kind":[]}),
        json!({"marks":false}),
        json!({"kind":"astryx","sources":[]}),
        json!({"kind":"astryx","resolved":true}),
        json!({"kind":"tailwind","name":true}),
        json!({"kind":"pen","source":[]}),
        json!({"kind":"shadcn","sources":true}),
        json!({"kind":"dtcg","sources":[]}),
        json!({"kind":"dtcg","sources":[pair.clone(),{}]}),
        json!({"kind":"dtcg","sources":[{"name":1,"text":""}]}),
        json!({"kind":"dtcg","sources":[{"name":"x","text":true}]}),
        json!({"kind":"tailwind","sources":[pair.clone(),pair.clone()]}),
        json!({"kind":"x","sources":many}),
        json!({"kind":"dtcg","sources":vec![pair.clone();257]}),
    ] {
        let error = plan(&req, None, &[]).unwrap_err();
        rows.push((
            "plan",
            request_fields(&req, None),
            error["message"].as_str().unwrap().to_string(),
        ));
    }
    for req in [
        json!({"kind":"tailwind","source":""}),
        json!({"kind":"tailwind","sources":[pair]}),
    ] {
        assert!(plan(&req, None, &[]).is_ok());
        rows.push(("plan", request_fields(&req, None), String::new()));
    }
    let src = "forma app\n";
    let design = exact_forma::parse(src).unwrap();
    for prefix in [
        "".to_string(),
        "a".repeat(127),
        "雪".repeat(128),
        "雪".repeat(129),
        "a".repeat(129),
    ] {
        let answer = match import_with("unknown", &[], Some(&prefix), &design, src, &[], None) {
            Some(Err(errors)) => errors[0].message.clone(),
            None => String::new(),
            _ => unreachable!(),
        };
        rows.push(("fe_prefix", prefix.into_bytes(), answer));
    }
    let root = std::env::temp_dir().join(format!("fe-sources-{}", std::process::id()));
    std::fs::create_dir_all(root.join("sub")).unwrap();
    for name in [
        "z.json",
        "a.json",
        "sub/雪.JSON",
        "x.Json",
        ".json",
        "file",
        "one.js",
        "other.jsonx",
    ] {
        std::fs::write(root.join(name), name).unwrap();
    }
    let mut inputs = Vec::new();
    for (key, t) in read_source(&root).unwrap().into_iter().rev() {
        inputs.extend([key, t]);
    }
    let mut answer = String::new();
    for (name, text) in read_source(&root).unwrap() {
        answer.push(0 as char);
        answer.push_str(&crate::fe::width(name.len()));
        answer.push_str(&crate::fe::width(text.len()));
        answer.push_str(&name);
        answer.push_str(&text);
    }
    rows.push((
        "fe_sources",
        crate::fe::packet(0, 0, &inputs.iter().map(String::as_str).collect::<Vec<_>>()),
        answer,
    ));
    std::fs::remove_dir_all(root).unwrap();
    crate::fe::save("plan.json", rows);
}
