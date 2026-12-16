// Compiled twice in auth.rs. The same input produces a complete transcript
// of the account table and the activation after both success and error.
fn auth_cases() -> Vec<serde_json::Value> {
    use serde_json::json;
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("app.contract");
    let template = include_str!("../tests/auth-cookie/app.json");
    std::fs::write(&path, include_str!("../tests/auth-cookie/app.contract")).unwrap();
    std::fs::write(temp.path().join("app.json"), template).unwrap();
    let manifest = serde_json::from_str(template).unwrap();
    let web = contract::web_auth(&manifest).unwrap().unwrap();
    let (mut compiled, _) = contract::compile_path_mapped_with_omissions(&path, false).unwrap();
    let mut cases = vec![];
    let tag = |name: &str| match name {
        "exactAccount" => 1,
        "exactSignIn" => 2,
        "exactSignOut" => 3,
        _ => 0,
    };
    let tags = |p: &exact_plan::Plan| {
        p.fetches
            .iter()
            .map(|f| tag(p.str(p.sources[f.source.0 as usize].name)))
            .collect::<Vec<_>>()
    };
    let mut missing = compiled.clone();
    lower(&mut missing, &json!({}));
    assert_eq!(missing, compiled);
    for _ in 0..2 {
        let old = compiled.clone();
        lower(&mut compiled, &manifest);
        let rows = compiled.fetches[old.fetches.len()..]
            .iter()
            .map(|f| {
                assert_eq!(f.body, f.document);
                assert_eq!(f.body, f.pointer);
                assert_eq!(f.params.start, f.headers.start);
                assert_eq!(f.params.len, 0);
                let (name, value) = match f.headers.len {
                    0 => (0, 0),
                    1 => {
                        let h = &compiled.fetch_parts[f.headers.start as usize];
                        (h.name.0, h.value.0)
                    }
                    _ => panic!("unexpected header count"),
                };
                [
                    f.source.0,
                    f.method.0,
                    f.url.0,
                    f.origin.0,
                    f.body.0,
                    f.headers.start,
                    f.headers.len,
                    name,
                    value,
                ]
            })
            .collect::<Vec<_>>();
        cases.push(json!({"op":"lower","sources":old.sources.iter().map(|s|tag(old.str(s.name))).collect::<Vec<_>>(),
            "fetches":tags(&old),"parts":old.fetch_parts.len(),"original":old.strings.iter().collect::<Vec<_>>(),
            "session":web.session,"login":web.sign_in,"logout":web.sign_out,
            "strings":compiled.strings.iter().collect::<Vec<_>>(),"rows":rows,
            "headers":compiled.fetch_parts.iter().map(|p|[p.name.0,p.value.0]).collect::<Vec<_>>() }));
    }
    let edits = [
        "credentials:'omit'",
        "const session=crypto.randomUUID()",
        "options.cache=forced?'reload':'default';",
        "if(success)row.value=answer.value;",
        "const result=turn(apply(decodeReply(entry,reply)));",
        "(accountValid(v),",
        "(accountLeave(),",
        "function turn(",
    ];
    let valid = edits.join(" ");
    let q = crate::resource::quote;
    for gate in [0, 1, 2] {
        for r in &mut compiled.resources {
            r.gate.len = gate;
        }
        let p = Plan::new(&compiled);
        let mut inputs = vec![(true, valid.clone())];
        if gate == 1 {
            inputs.push((false, valid.clone()));
            for hook in edits {
                inputs.push((true, valid.replace(hook, "")));
                inputs.push((true, valid.replace(hook, &hook.repeat(2))));
            }
        }
        for (present, input) in inputs {
            let mut activation = input.clone();
            let error = runtime(&p, present.then_some(&web), &mut activation).err();
            cases.push(json!({"op":"runtime","gate":gate,"web":present,"pages":!p.resource_pages.is_empty(),
                "rows":p.resources.iter().map(|r|{
                    let s=p.str(r.source);
                    if tag(s)==1 {1} else if p.fetch_named(s).is_some() {4} else {0}
                }).collect::<Vec<_>>(),"fetches":tags(&compiled),"app":q(&p.app_id),
                "issuer":q(&web.issuer),"session":q(&web.session),
                "input":input,"error":error,"activation":activation}));
        }
    }
    let p = Plan::new(&compiled);
    let census = crate::census::Census::default();
    cases.push(
        json!({"op":"other","declared":declared(&p),"refusal":refusal(&p,&census,false),
        "factory":p.fetches.iter().map(|f|factory(&p,f,"ƒ".into())).collect::<Vec<_>>(),
        "seen":p.resources.iter().map(|r|seen(&p,r,"read()".into())).collect::<Vec<_>>(),
        "reply":reply_fields(&p,"/*account.reply.raw*/").unwrap(),
        "script":account_script(true).unwrap()}),
    );
    cases
}
#[test]
fn web_active_auth_cases() {
    let rows = auth_cases();
    let data = rows.iter().map(|v| format!("{v}\n")).collect::<String>();
    std::fs::write(std::env::var_os("AUTH_CASES").unwrap(), data).unwrap();
}
