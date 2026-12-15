use crate::{control_roles as roles, cx::LowerCx, dr_view::View, icons::Target};
use contract_syntax::Span;
use serde_json::{Value, json};

pub fn controls(cases: &mut Vec<Value>) {
    let all = "android terminal windows linux macos ios web tvos";
    let inputs = [
        ("macos", "input type=\"range\" accent-color=\"blue\""),
        (
            "macos",
            "input type=\"checkbox\" disabled=true\n    input type=\"radio\" disabled=true",
        ),
        (all, "select"),
        (
            all,
            "column\n      progress value=3\n      progress start=5\n      progress\n      select",
        ),
        ("linux android", "select"),
        ("linux", "select"),
        ("web", "select"),
        (all, "button buttonStyle=\"filled\" disabled=true"),
        (all, "button buttonStyle=\"prominent-glass\" disabled=false"),
        ("ios", "button buttonStyle=\"bordered-prominent\""),
        (
            "macos",
            "input switch type=\"checkbox\"\n    input type=\"checkbox\" role=\"SWITCH\" disabled=true",
        ),
        (
            "macos",
            "input\n    input type=\"text\" background=\"red\"\n    textarea",
        ),
        (
            "macos",
            "input type=\"email\" background-color=\"red\"\n    input type=\"search\" background=none",
        ),
        (
            "macos",
            "column accent-color=\"red\"\n      select accent-color=\"auto\"\n      select accent-color=none",
        ),
        (all, "select appearance=\"NONE\""),
        (all, "input type=(ok ? \"radio\" : \"range\") disabled=ok"),
        ("web macos", "select class=(ok ? Hot : Cold)"),
        ("macos", "input class=(ok ? Hot : Cold) type=\"checkbox\""),
        (
            all,
            "column class=Hot\n      button buttonStyle=\"prominent-clear-glass\"\n      select",
        ),
        (
            all,
            "select class=\"Hot Cold\" accent-color=(ok ? none : \"auto\")",
        ),
        (
            "macos",
            "input type=ok\n    input type=\"file\"\n    progress value=false start=true",
        ),
        ("terminal", "select"),
        ("web", "select appearance=\"auto\""),
        ("web", "button buttonStyle=\"filled\""),
    ];
    for (i, (hosts, body)) in inputs.iter().enumerate() {
        let src = format!(
            "style Hot\n  accent-color=\"blue\"\n  role=\"switch\"\nstyle Cold\n  appearance=\"none\"\ncomponent App\n  state ok = false\n  view\n    {body}\n"
        );
        let file = contract_syntax::parse(&src).unwrap_or_else(|e| panic!("{src} {e:?}"));
        let nodes = &file.components[0].view;
        let mut cx = LowerCx::default();
        for host in hosts.split_whitespace() {
            cx.targets.push(Target {
                name: host.to_owned(),
                from: vec![format!("`{host}/`")],
            });
        }
        let ink = if i == 23 {
            None
        } else {
            Some((if i == 8 { 1.059 } else { 2.999 }, i % 2 == 1))
        };
        roles::note_accent(&mut cx, ink);
        let (r, d) = cx.accent_ink.unwrap_or((3.0, false));
        cases.push(json!(["control_roles_note_accent",[ink.is_some(),r,d],
            {"ret":true,"ink":if ink.is_some(){[1,r.to_bits(),d as u64]}else{[0;3]}}]));
        if i != 0 && i != 13 {
            cx.roles.push(("AccentColor".into(), Span::at(1, 1, 1, 0)));
        }
        cx.roles.push(("Field".into(), Span::at(2, 2, 2, 0)));
        let mut errors = vec![];
        roles::unreachable(&cx, nodes, &file.styles, &mut errors);
        let mut v = View::new(&file.styles);
        v.pack(&cx, nodes);
        let mut text = String::new();
        let mut rows = vec![];
        for e in errors {
            text += &e.message;
            rows.extend([
                match e.id {
                    "forma-contrast" => 1,
                    "forma-unreachable" => 2,
                    _ => panic!(),
                },
                v.spans.iter().position(|s| *s == e.span).unwrap(),
                text.len(),
            ]);
        }
        cases.push(
            json!(["control_roles",[v.text,v.attrs,v.expr,v.classes,v.nodes,v.targets,v.roles,r,d],
            {"ret":rows.len()/3,"records":rows,"dst":text}]),
        );
        if let contract_syntax::Node::Element { attrs, .. } = &nodes[0] {
            let mut view = View::new(&file.styles);
            let [lo, hi] = view.attributes(attrs);
            let ids: Vec<_> = roles::Rows::of(attrs, &file.styles)
                .all()
                .map(|a| view.refs.iter().position(|v| std::ptr::eq(a, *v)).unwrap())
                .collect();
            cases.push(json!([
                "control_roles_all",
                [view.text, view.attrs, view.expr, view.classes, lo, hi],
                ids
            ]));
        }
    }
}
