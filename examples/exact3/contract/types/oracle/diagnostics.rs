// Observe the private Rust modules at their actual signatures. Only the
// enclosing ComponentTypes is projected to its one relevant field.
use contract_syntax::{IdCarrier, Span};
use contract_types::{holes, Ty, TypeError, MAX_REFUSALS};
use sink::Sink;
#[path = "adapter/ty.rs"]
mod wire;
include!(env!("CT_DIAGNOSTICS"));
#[derive(Default)]
struct ComponentTypes {
    surfaces: surface_arguments::SurfaceArguments,
}

fn hex(a: &[u8]) -> String {
    a.iter().map(|b| format!("{b:02x}")).collect()
}

fn emit(s: &mut Sink, group: usize, op: usize, e: TypeError) {
    let old = s.errors.clone();
    let mut kind = 0;
    match op {
        0 => s.push(e.clone()),
        1 => {
            assert_eq!(s.keep(Err(e.clone())), Ty::Unknown);
            kind = 12;
        }
        2 => s.keep_unit(Err(e.clone())),
        3 => {
            assert_eq!(s.keep(Ok(Ty::String)), Ty::String);
            kind = 4;
        }
        _ => s.keep_unit(Ok(())),
    }
    let r = e.span;
    assert!(s.errors.starts_with(&old));
    if s.errors.len() > old.len() {
        assert_eq!(s.errors[old.len()], e);
    }
    println!(
        "sink\t{group}\t{op}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{kind}",
        hex(e.id.as_bytes()),
        hex(e.message.as_bytes()),
        r.line,
        r.col,
        r.end_col,
        r.source_id,
        s.errors.len()
    );
}

fn sink_cases() {
    let mut s = Sink::default();
    for (i, (id, msg, line)) in [
        ("extra", "first `?`", 1),
        ("other", "consequence `?`", 2),
        ("other", "?", 2),
        ("extra", "repeat", 1),
        ("type-hole", "`?`", 1),
        ("type-hole", "repeat", 1),
        ("type-missing-prop", "prop", 5),
        ("syntax-missing-prop", "prop", 5),
        ("syntax-unknown-component", "who", 6),
        ("type-unknown-component", "same", 6),
        ("other", "ordinary", 5),
        ("type-missing-prop", "different", 6),
        ("type-hole", "hole", 2),
        ("x", "ok", 42),
        ("x", "unit", 43),
    ]
    .into_iter()
    .enumerate()
    {
        emit(
            &mut s,
            0,
            if i >= 13 { i - 10 } else { i % 3 },
            TypeError {
                id,
                message: msg.into(),
                span: Span::point(line, 1),
            },
        );
    }
    let mut s = Sink::default();
    for i in 0..25 {
        let id = if i >= 22 {
            "type-hole"
        } else {
            "type-argument"
        };
        emit(
            &mut s,
            1,
            i % 3,
            TypeError {
                id,
                message: if i >= 22 { "`?`" } else { "ordinary" }.into(),
                span: Span::point(i as u32, 2),
            },
        );
    }
    let mut seed = 0x1275ac34u32;
    for g in 2..6 {
        let mut s = Sink::default();
        for i in 0..16 {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let id = [
                "syntax-unknown-component",
                "type-unknown-component",
                "type-hole",
                "other",
            ][(seed >> 20) as usize % 4];
            let span = Span::at(7, (seed >> 19) & 1, (seed >> 14) & 1, (seed >> 13) & 1);
            emit(
                &mut s,
                g,
                i % 3,
                TypeError {
                    id,
                    message: format!("β{i}"),
                    span,
                },
            );
        }
    }
    let mut s = Sink::default();
    for a in [
        Span::at(8, 1, 2, 0),
        Span::at(8, 1, 2, 1),
        Span::at(8, 1, 3, 1),
        Span::at(8, 2, 3, 1),
        Span::at(9, 2, 3, 1),
    ] {
        emit(
            &mut s,
            6,
            0,
            TypeError {
                id: "same",
                message: "distinct locations".into(),
                span: a,
            },
        );
    }
}

fn surface_cases() {
    let mut s = Sink::default();
    let mut inserted = std::collections::BTreeMap::new();
    let mut payloads = Vec::new();
    let mut sites = Vec::new();
    let mut i = 0;
    let mut visit = |enabled: bool, instance: u32, at: Span, args: Vec<Ty>| {
        if enabled && s.surfaces.is_none() {
            s.surfaces = Some(Default::default());
        }
        let bytes = wire::args(&args);
        s.surface_arguments(instance, at, args.clone());
        if enabled {
            inserted.entry((instance, at)).or_insert(i);
            payloads.push((i, args));
            if !sites.contains(&(instance, at)) {
                sites.push((instance, at));
            }
        }
        let c = ComponentTypes {
            surfaces: s.surfaces.clone().unwrap_or_default(),
        };
        let mut answers = Vec::new();
        for &(key, span) in &sites {
            let result = c.surface_arguments(key, span);
            let id = result.map_or(u32::MAX, |t| {
                let slot = inserted[&(key, span)];
                assert_eq!(
                    t,
                    payloads.iter().find(|a| a.0 == slot).unwrap().1.as_slice()
                );
                slot
            });
            answers.push(id.to_string());
        }
        println!(
            "surface\t{}\t{instance}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            enabled as u32,
            at.line,
            at.col,
            at.end_col,
            at.source_id,
            hex(&bytes),
            sites.len(),
            if answers.is_empty() { "-".to_owned() } else { answers.join(",") }
        );
        i += 1;
    };
    let a = Span::at(9, 2, 4, 1);
    visit(false, 0, a, vec![Ty::String]);
    visit(true, 2, a, vec![]);
    for (n, ty) in [
        Ty::Number,
        Ty::String,
        Ty::Bool,
        Ty::Unit,
        Ty::Unknown,
        Ty::Record("R".into()),
        Ty::Id("x".into(), IdCarrier::String),
        Ty::Id("x".into(), IdCarrier::Number),
        Ty::Option(Box::new(Ty::Bool)),
        Ty::BoundedList(Box::new(Ty::Number), 12),
        Ty::List(Box::new(Ty::Unit)),
        Ty::TaggedEnum("真".into()),
        Ty::Enum(vec!["x".into(), "y".into()]),
        Ty::Action(None),
        Ty::Action(Some(vec![])),
        Ty::Action(Some(vec![Ty::Number, Ty::Bool])),
    ]
    .into_iter()
    .enumerate()
    {
        visit(true, 1, Span::at(32 - n as u32, 2, 4, 1), vec![ty]);
    }
    for span in [
        a,
        Span::at(9, 2, 4, 2),
        Span::at(9, 2, 5, 1),
        Span::at(9, 3, 4, 1),
    ] {
        visit(true, 1, span, vec![Ty::String, Ty::Bool]);
    }
    for arg in [Ty::Bool, Ty::Number, Ty::Bool] {
        visit(true, 1, a, vec![Ty::String, arg]);
    }
    visit(true, 2, a, vec![]);
    visit(true, u32::MAX, a, vec![Ty::Unit]);
}
fn main() {
    sink_cases();
    surface_cases();
}
