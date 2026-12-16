mod pack;
use contract_syntax::{scope::STATUS_CALLS, Component, Expr, File, Node, Span, TypeExpr};
use contract_types::Shapes;
use pack::Pack;
use std::collections::BTreeMap;
type Aliases = BTreeMap<String, String>;
struct Definition {
    name: String,
    kind: &'static str,
    component: Option<String>,
}
struct Shadow {
    name: String,
    component: Option<String>,
    site: Option<u32>,
}
include!("original.rs");
fn record(kind: &str, p: Pack, answer: &str) {
    println!("{}", serde_json::json!([kind, p.finish(), answer]))
}
fn main() {
    let mut shapes = Shapes::default();
    for name in [
        "", "A-B", "A_B", "A_B_", "A+B", "$", "number", "class", "void", "2nd", "É☃", "class_",
        "unique", "__", "$A$", "_2nd", "one", "a$1", "9", "Z", "z",
    ] {
        shapes.map.insert(name.into(), Vec::new());
    }
    for editor in [true, false] {
        let by_name = aliases(&shapes, editor);
        let mut text = String::new();
        for key in shapes.map.keys() {
            if let Some(value) = by_name.get(key) {
                text.push_str(value)
            }
            text.push('\n');
        }
        record("symbol_aliases", alias_packet(&shapes, editor), &text);
    }
    for n in 0..=3 {
        for named in [false, true] {
            let types: Vec<String> = ["string", "number", "A[]"][..n]
                .iter()
                .map(|x| x.to_string())
                .collect();
            let names = named.then(|| (0..n).map(|i| format!("x{i}")).collect());
            let p = signature_packet(&names, &types, "void");
            record("symbol_signature", p, &signature(names, &types, "void"));
        }
    }
    for kind in [
        "local",
        "parameter",
        "id",
        "testId",
        "provide",
        "field",
        "state",
        "shape",
    ] {
        for (h, t, site, source) in [
            (None, None, None, 0),
            (None, None, Some(1), 0),
            (None, None, Some(0), 0),
            (Some("C"), Some("C"), None, 1),
            (Some("C"), Some("D"), None, 1),
            (Some("C"), None, None, 1),
        ] {
            let s = Shadow {
                name: "test".into(),
                component: h.map(str::to_string),
                site,
            };
            let d = Definition {
                name: "test".into(),
                kind,
                component: t.map(str::to_string),
            };
            let at = Span::at(2, 4, 8, source);
            record(
                "symbol_hides",
                hide_packet(&s, at, &d),
                if s.hides(at, &d) { "1" } else { "0" },
            );
        }
    }
    let file = contract_syntax::parse(
        "component App\n  state on = true\n  action flip\n    on = !on\n  view\n    text \"ok\"\n",
    )
    .unwrap();
    for (word, candidates) in [
        ("ab", vec!["abc"]),
        ("abc", vec!["ab"]),
        ("filp", vec!["flip"]),
        ("filp", vec!["flip", "flip"]),
        ("pat", vec!["path"]),
        ("pendin", vec!["pending"]),
        ("flop", vec!["flip", "flap"]),
        ("mø", vec!["mo"]),
        ("test", vec![]),
    ] {
        let mut c = file.components[0].clone();
        let a = c.actions[0].clone();
        c.actions.clear();
        for candidate in candidates {
            let mut action = a.clone();
            action.name = candidate.into();
            c.actions.push(action);
        }
        for (timer, call, locals) in [
            (false, false, vec![]),
            (false, true, vec![]),
            (true, false, vec![]),
            (false, false, vec!["flip"]),
        ] {
            let p = hint_packet(&file, &c, word, &locals, timer, call);
            record(
                "symbol_hint",
                p,
                suggestion(&file, &c, word, &locals, timer, call).unwrap_or_default(),
            );
        }
    }
    for n in [63, 64, 65] {
        let mut c = file.components[0].clone();
        c.actions[0].name = format!("{}b", "a".repeat(n - 1));
        let word = "a".repeat(n);
        record(
            "symbol_hint",
            hint_packet(&file, &c, &word, &[], false, false),
            suggestion(&file, &c, &word, &[], false, false).unwrap_or_default(),
        );
    }
}
