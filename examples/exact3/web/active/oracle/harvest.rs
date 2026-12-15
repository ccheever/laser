// Compiled as a child of the unmodified account module in the scratch crate.
#[test]
fn web_active_vectors() {
    let mut out = String::new();
    let mut emit = |op: &str, tag: u32, text: &str, answer: Result<String, String>| {
        let hex = |s: &str| s.bytes().map(|b| format!("{b:02x}")).collect::<String>();
        let (status, value) = match answer {
            Ok(s) => (0, s),
            Err(e) => (1, e),
        };
        out.push_str(&format!(
            "{op} {tag} {} {status} {}\n",
            hex(text),
            hex(&value)
        ));
    };
    let template = include_str!("../tests/auth-cookie/app.json");
    let temp = tempfile::tempdir().unwrap();
    let app = temp.path().join("app.contract");
    std::fs::write(&app, include_str!("../tests/auth-cookie/app.contract")).unwrap();
    std::fs::write(temp.path().join("app.json"), template).unwrap();
    let (mut compiled, _) = contract::compile_path_mapped_with_omissions(&app, false).unwrap();
    let manifest = serde_json::from_str(template).unwrap();
    for tag in [0, 1] {
        if tag == 1 {
            lower(&mut compiled, &manifest);
        }
        let p = Plan::new(&compiled);
        assert_eq!(declared(&p), tag != 0);
        if tag == 0 {
            let mut walks = String::new();
            for action in &p.actions {
                let code = p
                    .code(action.body)
                    .iter()
                    .map(|b| format!("{b:02x}"))
                    .collect::<String>();
                let instructions = crate::active::walk(&p, vec![action.body]);
                let words = instructions
                    .into_iter()
                    .flat_map(|i| {
                        [
                            i.pc as u64,
                            i.op as u64,
                            i.args[0],
                            i.args[1],
                            i.args[2],
                            i.number.to_bits(),
                        ]
                    })
                    .map(|word| word.to_string())
                    .collect::<Vec<_>>()
                    .join(" ");
                walks.push_str(&format!("{code} {words}\n"));
            }
            assert!(!walks.is_empty());
            std::fs::write(std::env::var_os("WALK_VECTORS").unwrap(), walks).unwrap();
        }
        for f in &p.fetches {
            let name = p.str(p.sources[f.source.0 as usize].name);
            emit("factory", tag, name, Ok(factory(&p, f, "ƒ".into())));
        }
        for row in &p.resources {
            emit(
                "seen",
                tag,
                p.str(row.source),
                Ok(seen(&p, row, "read()".into())),
            );
        }
        for t in [
            "",
            "x/*account.reply.raw*/y",
            "/*account.reply.raw*//*account.reply.raw*/",
        ] {
            emit("reply", tag, t, reply_fields(&p, t));
        }
        emit("script", tag, "", account_script(tag == 1));
        for live in [false, true] {
            let census = crate::census::Census::default();
            emit(
                "refusal",
                tag,
                if live { "1" } else { "0" },
                Ok(refusal(&p, &census, live).unwrap_or("").to_string()),
            );
        }
        let mut r = crate::live_replies::Replies::default();
        if tag == 1 {
            r.select_reader(9, exact_plan::Code { offset: 0, len: 0 });
        }
        for t in [
            "",
            "aif(row.text!==undefined){x",
            "if(row.text!==undefined){if(row.text!==undefined){",
        ] {
            emit("patch", tag, t, r.patch(t.to_string()));
        }
    }
    std::fs::write(std::env::var_os("ACTIVE_VECTORS").unwrap(), out).unwrap();
}
