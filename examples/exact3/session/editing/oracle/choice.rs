#[cfg(adapted)]
use crate::ses_bindings as k;
use contract_syntax::{Attr, Expr, File, Node, Span, TemplatePart};
use exact_session::edit::Refusal;
use serde_json::json;
use std::path::{Path, PathBuf};
include!("choice_types.rs");
include!("expression.rs");
#[cfg(not(adapted))]
include!("stock_choice.rs");
#[cfg(adapted)]
include!("choice_projection.rs");

fn names() {
    let pos = Span::point(2, 3);
    let s = |name: &str| Expr::Str(name.into(), pos);
    let t = |name: &str| TemplatePart::Text(name.into());
    let hole = || TemplatePart::Expr(s("term"));
    let branch = |a, b| Expr::Ternary(Box::new(s("cond")), Box::new(a), Box::new(b), pos);
    for expr in [
        s(""),
        s("x"),
        Expr::Number(12., pos),
        Expr::Template(vec![], pos),
        Expr::Template(vec![t("x")], pos),
        Expr::Template(vec![hole(), t("x")], pos),
        Expr::Template(vec![t("x"), hole()], pos),
        Expr::Template(vec![t("x"), hole(), t("é")], pos),
        Expr::Template(vec![hole(), t("exclusive"), hole()], pos),
        branch(Expr::Template(vec![t("prefix"), hole()], pos), s("x")),
        branch(s(""), s("")),
        Expr::Ternary(
            Box::new(Expr::Number(0., pos)),
            Box::new(s("")),
            Box::new(s("")),
            pos,
        ),
        branch(s("x"), s("é")),
        branch(branch(s("none"), s("x")), s("é")),
        branch(s("a"), Expr::Template(vec![t("x"), hole()], pos)),
    ] {
        let mut bytes = Vec::new();
        name_expr(&expr, &mut bytes);
        for id in ["", "x", "é", "cond", "xé", "xyx", "xx", "other"] {
            let yes = may_name(&expr, id);
            let kind = if !yes {
                0
            } else if matches!(expr, Expr::Str(..)) {
                1
            } else {
                2
            };
            println!("{}", json!(["name", bytes, id, kind]));
        }
    }
}

fn choose(id: &str, variants: &[u32]) {
    let mut targets = Targets::default();
    let mut names = vec![];
    for (n, &kind) in variants.iter().enumerate() {
        let span = Span::point(n as u32 + 10, 100 - n as u32);
        let path = format!("a{n}/子.contract");
        let target = Target {
            path: path.clone().into(),
            head: span,
            at: span,
            component: None,
            argument: None,
        };
        if kind == 1 {
            targets.literal.push(target)
        } else {
            targets.computed.push(target)
        }
        names.push((path, span.line, span.col));
    }
    let called = std::cell::RefCell::new(Vec::new());
    let answer = targets.only(id, |path| {
        let name = path.to_str().unwrap();
        called.borrow_mut().push(name.to_owned());
        name.to_owned()
    });
    let (path, error) = match answer {
        Ok(site) => (Some(site.path), None),
        Err(Refusal::Target(note)) => (None, Some(note)),
        _ => panic!(),
    };
    println!(
        "{}",
        json!([
            "choice",
            id,
            variants,
            names,
            called.into_inner(),
            path,
            error
        ])
    );
}

pub fn cases() {
    names();
    for kinds in [
        &[][..],
        &[1],
        &[0],
        &[0, 0],
        &[1, 0, 0],
        &[1, 1],
        &[1, 1, 1, 0],
    ] {
        for id in ["x", "\n\t\"\0\\é\u{301}\u{200d}\u{7f}"] {
            choose(id, kinds);
        }
    }
    let text = "component App\n  view\n    column testId=\"x\"\n      text \"A\" testId=\"y\"\n";
    let tree = contract_syntax::parse(text).unwrap();
    let mut targets = Targets::default();
    targets.read(Path::new("one"), &tree, "x");
    assert_eq!(targets.literal.len(), 1);
    assert_eq!(targets.literal[0].head.line, 3);
    assert!(targets.computed.is_empty());
}

#[cfg(adapted)]
pub fn check_generated(expr: &Expr, id: &str, i: usize) {
    mod stock {
        use super::{Attr, Expr, File, Node, Path, PathBuf, Refusal, Span};
        include!("choice_types.rs");
        include!("stock_choice.rs");
        pub fn possible(expr: &Expr, id: &str) -> bool {
            may_name(expr, id)
        }
        pub fn absent(id: &str) -> Refusal {
            Targets::default()
                .only(id, |_| unreachable!())
                .err()
                .unwrap()
        }
    }
    assert_eq!(
        may_name(expr, id),
        stock::possible(expr, id),
        "name {i} {expr:?} {id:?}"
    );
    let refusal = Targets::default()
        .only(id, |_| unreachable!())
        .err()
        .unwrap();
    assert_eq!(refusal, stock::absent(id), "display {i} {id:?}");
}
