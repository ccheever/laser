fn tool_cases() {
    use contract_syntax::tool::{Consequence, Tool};
    let template=contract_syntax::parse("component App:\n  state a = 0\n  mutation m as shape string\n  action moveA:\n    a = 2\n  action tick:\n    a = 1\n  view:\n    text \"app\"\n").unwrap();
    let mut cases = Vec::new();
    for cmd in tools::SKIPPED.iter().chain(tools::RUN).chain(&["unknown"]) {
        for reads in [true, false] {
            cases.push((*cmd, reads, 0));
        }
    }
    for i in 1..=10 {
        cases.push(("unknown", true, i))
    }
    for (cmd, reads, mode) in cases {
        let mut f = template.clone();
        let root = &mut f.components[0];
        let span = root.actions[0].span;
        let tool = Tool {
            name: "inspect".into(),
            consequence: if reads {
                Consequence::Reads
            } else {
                Consequence::Writes
            },
            additive: false,
            idempotent: false,
            closed: false,
            description: "test".into(),
            action: ((if mode == 3 { "missing" } else { "moveA" }).into(), span),
            returns: None,
            fails: None,
            available: None,
            span,
        };
        root.tools.push(tool.clone());
        if mode == 2 {
            root.tools.push(tool.clone())
        }
        let mut types = vec![];
        for name in ["returns", "fails", "available"] {
            let mut d = root.states[0].clone();
            d.name = Tool::derive("inspect", name);
            root.derives.push(d);
            types.push(
                if (mode == 4 && name == "fails") || (mode == 5 && name == "available") {
                    Ty::Number
                } else {
                    Ty::Bool
                },
            );
        }
        let call = |action: &str| Stmt::Call {
            action: action.into(),
            args: vec![],
            body: vec![],
            authored: 0,
            curried: 0,
            binding: None,
            span,
        };
        let command = |name: &str| Stmt::Command {
            name: name.into(),
            args: vec![],
            span,
        };
        root.actions[0].body = vec![command(if mode == 2 { "focus" } else { cmd })];
        if mode >= 6 {
            root.actions[0].body = vec![call("tick")];
            root.actions[1].body = vec![
                call("moveA"),
                command(if mode == 8 { "focus" } else { cmd }),
            ];
            if mode == 7 {
                root.actions[0].body.push(command("postMessage"))
            }
            if mode >= 9 {
                root.mutations[0].then = if mode == 9 {
                    Some(("tick".into(), span))
                } else {
                    None
                };
                root.actions[0].body = vec![Stmt::Send {
                    target: "m".into(),
                    source: "query".into(),
                    args: vec![],
                    span,
                }];
            }
        }
        if mode == 1 {
            let mut other = root.clone();
            other.name = "Other".into();
            f.components.push(other)
        }
        let root = &f.components[0];
        let mut p = Pack::default();
        let mut params = p.tools(&f, root, &types).to_vec();
        let mut l = Lowerer::new(root);
        let mut checked = contract_types::ComponentTypes::default();
        checked.derives = types;
        l.types.components.push(checked);
        match l.tools(&f) {
            Ok(()) => {
                let t = &l.b.plan().tools[0];
                packet(
                    5,
                    &p,
                    &params,
                    &[
                        0,
                        t.action.0,
                        t.returns.unwrap().0,
                        t.fails.unwrap().0,
                        t.available.unwrap().0,
                    ],
                    "",
                )
            }
            Err(es) => {
                let e = &es[0];
                let (code, extra) = match e.id {
                    "tool-root" => (1, "Other"),
                    "tool-duplicate" => (2, ""),
                    "tool-action" => (3, "missing"),
                    "tool-condition-type" => (4, "Number"),
                    "tool-reads-command" => (5, if mode == 7 { "postMessage" } else { cmd }),
                    "tool-command" => (6, cmd),
                    _ => panic!(),
                };
                params.extend(p.text(extra));
                packet(5, &p, &params, &[code], &e.message)
            }
        }
    }
}
