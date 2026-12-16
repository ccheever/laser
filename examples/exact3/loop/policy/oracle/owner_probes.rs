#[cfg(test)]
#[test]
fn policy_owner_vectors() {
    use serde_json::json;
    use std::io::Write;
    let mut trace = std::fs::File::create(std::env::var("LO_OWNER_RECORD").unwrap()).unwrap();
    let mut emit = |v: serde_json::Value| writeln!(trace, "{v}").unwrap();
    let simple = "[[owner]]\npath='leaf'\nowner='one'\n";
    let main=format!("{simple}[[owner]]\npath='leaf/n'\nowner='two'\nprose=true\n[[shared]]\nfile='copied/*.toml'\narray='copy'\nkey='path'\n[[shared]]\nfile='owners.toml'\narray='owner'\nkey='path'\n[[shared]]\nfile='pieces.toml'\narray='piece'\nkey='path'\n");
    let new = main.replace("one", "three");
    let table = Owners::parse(&main).unwrap();
    let merged = Owners::parse(&new).unwrap();
    for doc in [
        "",
        "owner=[]",
        "owner=5",
        "owner=[{}]",
        "[[owner]]\nowner='x'",
        "[owner]",
        "unknown=3",
        "owner=[{path='x',owner='o',prose=false}]",
        "[[owner]]\npath='x'\nowner='a'\nfoo=1",
        "[[owner]]\npath='abc'\npath='x'",
        "[[owner]]\npath=false\nowner='y'",
        "owner=[]\nshared=[{}]",
        &main,
        &new,
        &format!("{simple}{simple}"),
    ] {
        emit(json!(["parse", doc, Owners::parse(doc)]));
    }
    for path in [
        "", "/abs", "a/b/..", "a/../b", "./a", ".", "..", "a/./b", "a//", "a/", "éa", "x..", "...",
        "a/.",
    ] {
        let doc = simple.replace("leaf", path);
        emit(json!(["parse", doc, Owners::parse(&doc)]));
    }
    for path in [
        "/\\u0001\\u007F\\u0080\\u00A0",
        "/\\u0300\\u200D\\U0001F600",
        "/\\n\\t\\r\\u0000\\\\\\\"",
    ] {
        let doc = format!("[[owner]]\npath=\"{path}\"\nowner='one'");
        emit(json!(["parse", doc, Owners::parse(&doc)]));
    }
    for owner in ["", " ", "\u{3000}", "\u{a0}", "\u{200b}", "x y"] {
        let doc = simple.replace("one", owner);
        emit(json!(["parse", doc, Owners::parse(&doc)]));
    }
    for f in [
        "leaf",
        "copied/a.toml",
        "copied/.toml",
        "copied/a/b.toml",
        "copied/.tom",
        "owners.toml",
        "owners.tomlx",
        "loop/tables/units/.toml",
        "loop/tables/units/a/b.toml",
        "loop/tables/units/x.toml",
    ] {
        emit(json!(["shared", &table, f, table.shared_file(f)]));
    }
    let names = ["leaf", "leaf/n/foo", "leafy", "z", "z", "", "leaf/n"];
    emit(json!(["coverage", &table, names, table.coverage(names)]));
    let mut auth = |file: &str, old: &str, next: &str, submitted: &str, has: bool| {
        let read = |s: &str| {
            if let Some(e) = s.strip_prefix('!') {
                Err(e.to_owned())
            } else {
                Ok(s.to_owned())
            }
        };
        let mut asked = false;
        let requests = std::cell::RefCell::new(Vec::new());
        let reply = table.authorize(
            file,
            [read(old), read(next)],
            has.then_some(&merged),
            || {
                asked = true;
                read(submitted)
            },
            |name, before| {
                requests.borrow_mut().push((name.to_owned(), before));
                (name == "pkg").then(|| {
                    if before {
                        "leaf/".to_owned()
                    } else {
                        "leaf/n//".to_owned()
                    }
                })
            },
        );
        emit(json!([
            "auth",
            &table,
            has.then_some(&merged),
            file,
            [read(old), read(next), read(submitted)],
            asked,
            requests.into_inner(),
            reply
        ]));
    };
    for file in ["leaf/n/x", "absent", "copied/not/a.toml"] {
        auth(file, "", "", "", true);
        auth(file, "!before", "!after", "", true);
    }
    for (file, array) in [
        ("owners.toml", "owner"),
        ("copied/a.toml", "copy"),
        ("pieces.toml", "piece"),
    ] {
        let a = format!("[[{array}]]\npath='leaf'\n");
        let b = a.replace("leaf", "leaf/n");
        let both = format!("{a}\n{b}");
        for change in [
            both.clone(),
            a.clone(),
            b.clone(),
            format!("{b}{a}"),
            format!("\n{both}"),
            format!("{both}# comment\n"),
            format!("{both}\n"),
            both.replace("\n\n", "\n"),
            both.replace("leaf/n", "../bad"),
            both.replace("leaf/n", "other"),
            format!("{both}extra=2\n"),
            both.replace("path=", "path = "),
            both.replace("leaf/n", "leaf"),
            "[".into(),
            "".into(),
        ] {
            auth(file, &both, &change, "", true);
        }
        auth(file, "", &both, "", true);
        auth(file, "!gone", "x", "", true);
    }
    let unit = "loop/tables/units/a.toml";
    let a = "check='ok'\npaths=['leaf/']\nbudget_ms=10\nmeasured_ms=3\nreadings_ms=[1,2,3,4,5]\n";
    for b in [
        a.to_owned(),
        a.replace("ok", "new"),
        a.replace("10", "12"),
        a.replace("=3", "=2"),
        a.replace("1,2", "2,2"),
        format!("{a}prepare='x'\n"),
        format!("{a}unknown=1\n"),
        format!("{a}package='pkg'"),
        format!("{a}package='gone'"),
        "".into(),
        "check='x'".into(),
        "check=3".into(),
        "other=1".into(),
        "[".into(),
        "!read failed".into(),
    ] {
        auth(unit, a, &b, a, true);
        auth(unit, &b, &b, &b, true);
        auth(unit, "", &b, &b, false);
    }
    auth(unit, "", a, "!submit", true);
    auth(unit, "!same", "!same", "", true);
    auth(unit, "", a, "check=2", true);
}
