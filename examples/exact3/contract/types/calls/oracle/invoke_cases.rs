use super::*;
use crate::{calls::infer_call, checks, ids, shadows, Stdlib};
pub(crate) fn handler(op: u32, name: &str, args: &[Expr], sc: &Scope, s: &Shapes) {
    let mut p = input::invocation(name, args, sc, s);
    p[3] = (op == 5) as u32;
    p[4] = if op >= 9 && p[5] != 0 {
        crate::routes::value_call(name, args, sc, s) as u32
    } else {
        0
    };
    record("invoke", &p, name, "", "", "", op, &[])
}
pub(crate) fn parameter(
    op: u32,
    name: &str,
    args: &[Expr],
    i: usize,
    e: &Expr,
    spec: &str,
    r: Option<(&str, &str)>,
) {
    let (lo, hi) = r.unwrap_or(("", ""));
    record(
        "spec",
        &input::spec_arg(i, e),
        name,
        spec,
        input::style(args),
        "",
        op + ((lo.len() as u32) << 8),
        format!("{lo}{hi}").as_bytes(),
    )
}
pub(crate) fn result(name: &str, f: Stdlib, given: &[Ty]) {
    let op = match (f, given.first()) {
        (Stdlib::FormatNumber, _) => 1,
        (Stdlib::First | Stdlib::At, Some(Ty::List(_) | Ty::BoundedList(..))) => 2,
        _ => 0,
    };
    record(
        "return",
        &[1, given.first().map_or(12, input::tag)],
        name,
        "",
        "",
        "",
        op,
        &[],
    )
}
fn run_case(n: &str, args: &[Expr], sc: &Scope, s: &Shapes) {
    let reply = infer_call(n, args, site(99), sc, s);
    #[cfg(not(record_vectors))]
    println!("call {n} {reply:?}");
    #[cfg(record_vectors)]
    if let Err(e) = reply {
        if let Some((params, _)) = s.fns.get(n) {
            if e.id == "type-arity" {
                record(
                    "error",
                    &[0],
                    &checks::call_arity(n, args.len(), params),
                    &shadows::note(n, None, s),
                    "",
                    "",
                    1,
                    e.message.as_bytes(),
                );
            }
        }
        if e.id != "type-argument" {
            return;
        }
        let Some(i) = args.iter().position(|arg| arg.span() == e.span) else {
            return;
        };
        let label = contract_syntax::idioms::argument(n, i);
        let Ok(t) = crate::infer(&args[i], sc, s) else {
            return;
        };
        if let Some((params, _)) = s.fns.get(n) {
            let pt = &params[i];
            let hint = shadows::note(n, None, s) + &ids::mismatch_hint(pt, &t);
            record(
                "error",
                &[1],
                &label,
                &pt.to_string(),
                &t.to_string(),
                &hint,
                2,
                e.message.as_bytes(),
            );
        } else if let Some((Ref::Action(_) | Ref::Prop(_), Ty::Action(Some(params)))) = sc.lookup(n)
        {
            let pt = &params[i];
            let mut extra = crate::enums::rejection(pt, &args[i]);
            let split = extra.len() as u32;
            extra.push_str(&shadows::note(n, Some(sc.component()), s));
            record(
                "error",
                &[3, split, 1],
                contract_syntax::inline::calls::shown(n),
                &pt.to_string(),
                &t.to_string(),
                &extra,
                2,
                e.message.as_bytes(),
            );
        } else if let Some(f) = Stdlib::from_name(n) {
            if crate::lists::is_list_op(f) {
                return;
            }
            record(
                "error",
                &[2, i as u32, input::tag(&t)],
                &label,
                checks::roster_spelling(f, f.params()[i]),
                &t.to_string(),
                n,
                2,
                e.message.as_bytes(),
            );
        }
    }
}
fn num(i: u32) -> Expr {
    Expr::Number(1., site(i))
}
fn str_at(v: &str, i: u32) -> Expr {
    Expr::Str(v.into(), site(i))
}
fn list_at(i: u32) -> Expr {
    Expr::List(vec![num(9)], site(i))
}
pub fn run() {
    let mut s = Shapes::default();
    let mut sc = Scope::default();
    s.declared.insert("P".into());
    s.map.insert("P".into(), vec![]);
    for n in [
        "composite key",
        "t",
        "formatId",
        "path",
        "pending",
        "failed",
        "failure",
        "current",
        "hasMore",
        "capped",
        "P",
        "go",
        "prop",
        "next",
        "foo",
        "now",
        "First",
        "newThing",
        "map",
        "exactTime",
    ] {
        for args in [
            vec![],
            vec![num(1)],
            vec![Expr::Ident("missing".into(), site(1))],
        ] {
            run_case(n, &args, &sc, &s)
        }
    }
    for f in Stdlib::ALL {
        run_case(f.name(), &[], &sc, &s);
        for count in [f.min_arity(), f.params().len()] {
            run_case(
                f.name(),
                &(0..count).map(|j| num(1 + j as u32)).collect::<Vec<_>>(),
                &sc,
                &s,
            );
        }
    }
    for n in [
        "first",
        "at",
        "sum",
        "length",
        "isEmpty",
        "toFixed",
        "round",
        "performanceNow",
        "max",
        "parseNumber",
        "formatTime",
        "indexOf",
        "slice",
        "includes",
        "toString",
        "formatNumber",
    ] {
        for arg in [
            num(1),
            str_at("name", 1),
            Expr::Bool(true, site(1)),
            list_at(1),
        ] {
            for count in 0..=3 {
                let mut args = vec![arg.clone()];
                args.extend((0..count).map(|j| num(j + 2)));
                run_case(n, &args, &sc, &s)
            }
        }
    }
    for style in ["decimal", "compact", "percent", "currency", "bad"] {
        for arg in [
            num(3),
            str_at("USD", 3),
            Expr::Bool(true, site(3)),
            Expr::Ident("x".into(), site(3)),
        ] {
            run_case("formatNumber", &[num(1), str_at(style, 2), arg], &sc, &s)
        }
        run_case("formatNumber", &[num(1), str_at(style, 2)], &sc, &s)
    }
    sc.push(vec![
        (
            "go".into(),
            Ref::Action(0),
            Ty::Action(Some(vec![Ty::Bool])),
        ),
        ("prop".into(), Ref::Prop(0), Ty::Action(None)),
        ("next".into(), Ref::Slot(1), Ty::Action(None)),
        ("act".into(), Ref::Action(1), Ty::Bool),
        ("max".into(), Ref::Prop(2), Ty::Action(None)),
    ]);
    for n in [
        "go", "prop", "next", "act", "max", "t", "formatId", "path", "P", "failed",
    ] {
        run_case(n, &[num(1)], &sc, &s)
    }
    for n in ["go", "max", "t", "formatId", "path", "P", "myFn", "failed"] {
        s.fns.insert(n.into(), (vec![Ty::Bool], Ty::Number));
        for args in [
            vec![],
            vec![num(1)],
            vec![Expr::Bool(true, site(1))],
            vec![num(1), num(2)],
        ] {
            run_case(n, &args, &sc, &s)
        }
    }
}
