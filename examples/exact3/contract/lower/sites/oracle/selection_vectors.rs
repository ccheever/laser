use super::{bytes, words};
use crate::sites_projection::{bindings, conflicts, Shape, ABSENT};
use crate::{
    selection::{Authored, Choice},
    CaptureSites, Origin, Sites, Written,
};
use contract_syntax::{Attr, Expr, File, Span};
use exact_plan::{
    asm::{Arg, Asm},
    BindingKind, BindingsRow, Code, NodesId, Opcode,
};
use std::collections::{BTreeMap, BTreeSet};

fn arm(file: &File, attr: &Attr, painted: &[u8], variant: &str) {
    let ex = contract_syntax::expand_mapped(file).unwrap();
    let mut sites = Sites::declared(file, &ex, CaptureSites::Selection);
    let mut plan = exact_plan::builder::PlanBuilder::new(0, 0).plan().clone();
    plan.code = painted.to_vec().into();
    let index = Authored::new(file);
    let site = file
        .authored_attributes()
        .find(|s| s.attribute().span == attr.span)
        .unwrap();
    let mut shape = Shape::from(&site);
    // One-token conditions can name the same token twice. Intern both
    // input and result spans under Rust Span equality.
    for field in [3, 4, 6, 7, 9, 10] {
        let id = shape.words[field];
        if id != ABSENT {
            let span = shape.spans[id as usize];
            shape.words[field] =
                u32::try_from(shape.spans.iter().position(|v| *v == span).unwrap()).unwrap();
        }
    }
    let name = attr.name.as_str();
    let written = if variant == "name" { "wrong" } else { name };
    let mut rows: Vec<_> = shape
        .rows
        .iter()
        .map(|&id| BindingsRow {
            kind: BindingKind::Style,
            id: id as u16,
            expr: Code {
                offset: 0,
                len: u32::try_from(painted.len()).unwrap(),
            },
            written: true,
        })
        .collect();
    if rows.is_empty() {
        return;
    }
    let mut origins = vec![
        Origin::Own(Some(Written {
            span: attr.span,
            name: written.into()
        }));
        rows.len()
    ];
    let mut competing = BTreeSet::new();
    let mut looks = vec![];
    let mut styles = BTreeMap::new();
    let mut class = None;
    let mut classes = vec![];
    let mut ids = [ABSENT; 2];
    let last = *rows.last().unwrap();
    match variant {
        "missing" => {
            rows.pop();
            origins.pop();
        }
        "expr" => {
            rows[1].expr.len -= 1;
        }
        "span" => {
            origins[1] = Origin::Tag;
        }
        "id" => rows[0].id += 1,
        "competing" => {
            competing.insert(last.id);
        }
        "look" => looks.push((1, vec![last])),
        "prop" => rows[0].kind = BindingKind::Prop,
        "origin" => origins[0] = Origin::Tag,
        "class" | "class_no" | "unrelated" => {
            let s = attr.span;
            let a = Expr::Ident("A".into(), s);
            let b = Expr::Ident("B".into(), s);
            let expr = match variant {
                "class_no" => {
                    ids = [ABSENT, 0];
                    Expr::Ternary(Box::new(Expr::Bool(true, s)), Box::new(b), Box::new(a), s)
                }
                "class" => {
                    ids[0] = 0;
                    a
                }
                _ => b,
            };
            class = Some(Attr {
                value: expr,
                name: "class".into(),
                span: s,
                written: true,
            });
            styles.insert("A".to_string(), vec![attr.clone()]);
            for r in crate::anatomy::rows_of(attr) {
                classes.extend([0, r as u32]);
            }
        }
        _ => {}
    }
    let range = variant.starts_with("range");
    if range {
        for row in &mut rows {
            row.expr.offset = if variant == "range_overflow" {
                u32::MAX
            } else {
                1
            };
        }
        if variant == "range_skip" {
            competing.insert(last.id);
        }
        if variant == "range_valid" {
            plan.code = [vec![255], painted.to_vec()].concat().into();
        }
    }
    let node = NodesId(0x81234567);
    sites.arm_program.extend([1, 2, 3]);
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        index.record(
            &mut sites,
            node,
            &plan,
            &rows,
            &origins,
            &competing,
            &looks,
            class.as_ref(),
            &styles,
        )
    }));
    let refused = result.is_err();
    assert_eq!(refused, matches!(variant, "range_past" | "range_overflow"));
    let group = if range { "ranges" } else { "arms" };
    let mut expected = vec![];
    if let Some(a) = sites.attribute_arms.first() {
        let id =
            |s: Span| u32::try_from(shape.spans.iter().position(|v| *v == s).unwrap()).unwrap();
        expected.extend([
            u32::try_from(a.key >> 32).unwrap(),
            u32::try_from(a.key & 0xffff_ffff).unwrap(),
            a.winner.offset,
            a.winner.len,
            id(a.leaves[0][0]),
            id(a.leaves[0][1]),
            id(a.leaves[1][0]),
            id(a.leaves[1][1]),
            id(a.condition[0]),
            id(a.condition[1]),
        ]);
    }
    // A row whose logical first binding declined cannot emit a second gap.
    assert!(sites.attribute_arms.len() <= 1);
    println!("VECTOR {group} cl_sites_test_arm(refused: {refused}, raw: {}, attr: {}, target: {}, other: {}, styles: {}, a: {}, b: {}, name: {}, written: {}, canonical: {}, code: {}, yes: {}, no: {}, expected: {}, program: {})",
        words(&bindings(&rows,&origins)),words(&shape.words),words(&shape.rows),
        words(&conflicts(&competing,&looks)),words(&classes),ids[0],ids[1],
        bytes(name.as_bytes()),bytes(written.as_bytes()),bytes(shape.canonical.as_bytes()),
        bytes(&plan.code),shape.bits[0],shape.bits[1],words(&expected),bytes(&sites.arm_program[3..]));
}

fn code(op: Opcode, inv: bool, neg: bool) -> Vec<u8> {
    let mut a = Asm::new();
    match op {
        Opcode::Bool => {
            a.bool(true);
        }
        Opcode::LoadSlot | Opcode::LoadDerive => {
            a.op(op, &[Arg::Idx(0x83456789)]);
        }
        _ => {
            a.op(op, &[Arg::U16(273)]);
        }
    }
    if inv {
        a.simple(Opcode::Not);
    }
    let otherwise = a.label();
    let end = a.label();
    a.jump_if_false(otherwise).number(1.0);
    if neg {
        a.simple(Opcode::Neg);
    }
    a.jump(end).place(otherwise).number(2.0);
    if neg {
        a.simple(Opcode::Neg);
    }
    a.place(end);
    a.finish()
}

fn arm_cases() {
    for (name, expr) in [
        ("gap", "on ? 1 : 2"),
        ("opacity", "on ? -1 : -2"),
        ("row-gap", "!on ? 1 : 2"),
        ("scale", "on ? 1 : 2"),
        ("animation", "on ? 1 : 2"),
        ("transform", "on ? 1 : 2"),
        ("gap", "on && on ? 1 : 2"),
        ("gap", "on ? on : 2"),
        ("gap", "on ? 1 : on"),
        ("gap", "3"),
        ("padding", "on ? 1 : 2"),
        ("color", "on ? 1 : 2"),
        ("gap", "-on ? 1 : 2"),
        ("gap", "!1 ? 1 : 2"),
        ("gap", "on ? !1 : 2"),
        ("gap", "on ? 1 : -on"),
        ("gap", "on ? -(-1) : 2"),
    ] {
        let file = contract_syntax::parse(&format!(
            "component App\n  state on = true\n  view\n    column {name}=({expr})\n"
        ))
        .unwrap();
        let site = file.authored_attributes().next().unwrap();
        let attr = site.attribute();
        let original = code(Opcode::LoadSlot, expr.starts_with('!'), expr.contains('-'));
        arm(&file, attr, &original, "normal");
        if name == "gap" && expr == "on ? 1 : 2" {
            for variant in [
                "missing",
                "expr",
                "span",
                "id",
                "competing",
                "look",
                "prop",
                "origin",
                "name",
                "class",
                "class_no",
                "unrelated",
            ] {
                arm(&file, attr, &original, variant);
            }
            for op in [
                Opcode::LoadDerive,
                Opcode::LoadItem,
                Opcode::LoadBound,
                Opcode::LoadParam,
                Opcode::Bool,
            ] {
                arm(&file, attr, &code(op, true, false), "normal");
            }
            for i in [0, 1, 5, 6, 9, 10, 11, 18, 19, 20, 23, 24, 25, 32, 33] {
                let mut changed = original.clone();
                changed[i] ^= 1;
                arm(&file, attr, &changed, "normal");
            }
            for n in [0, 1, 5, 6, 10, 12, 19, 21, 24, 29, 33] {
                arm(&file, attr, &original[..n], "normal");
            }
            let mut trailing = original.clone();
            trailing.push(0);
            arm(&file, attr, &trailing, "normal");
            for variant in ["range_valid", "range_skip", "range_past", "range_overflow"] {
                arm(&file, attr, &original, variant);
            }
        }
    }
}

fn pipeline(file: &File) {
    let checked = contract_types::check_all(file, true, crate::tags::style, None).unwrap();
    let analysis = contract_analyze::check_all(&checked).unwrap();
    let (plan, sites) = crate::lower_all(
        &checked,
        &analysis,
        None,
        CaptureSites::Selection,
        crate::Profile::Web,
        None,
    )
    .unwrap();
    let sites = sites.unwrap();
    for a in &sites.attribute_arms {
        let n = plan.node(NodesId(u32::try_from(a.key >> 32).unwrap()));
        let b = n
            .bindings
            .iter()
            .find_map(|bid| {
                let row = plan.bindings.get(bid.0 as usize).unwrap();
                (row.id as u64 == a.key & 0xffffffff && row.kind == BindingKind::Style)
                    .then_some(row)
            })
            .unwrap();
        let attr = file
            .authored_attributes()
            .find(|s| s.condition_range() == Some((a.condition[0], a.condition[1])))
            .unwrap();
        arm(file, attr.attribute(), plan.code(b.expr), "normal");
        println!(
            "VECTOR painted cl_sites_test_paint(code: {}, expected: {})",
            bytes(plan.code(b.expr)),
            bytes(&sites.arm_program)
        );
    }
}

pub(super) fn collect() {
    arm_cases();
    for guard in ["show", "(show)", "!(show)", "!((show))"] {
        let mut file = contract_syntax::parse_source(ROOT, 3).unwrap();
        let panel=format!("component Panel:\n  props:\n    show: bool\n  view:\n    column gap=({guard} ? 1 : 2)\n");
        let child = contract_syntax::parse_source(&panel, 9).unwrap();
        file.names.extend(child.names).unwrap();
        file.components.extend(child.components);
        pipeline(&file);
    }
    let source = "component App\n  state on = true\n  view\n    column gap=(on ? 1 : 2)\n";
    pipeline(&contract_syntax::parse(source).unwrap());
    for (tag, mode) in [
        (0, CaptureSites::None),
        (1, CaptureSites::Mapped),
        (2, CaptureSites::WithOmissions),
        (6, CaptureSites::Publication { omissions: false }),
        (6, CaptureSites::Publication { omissions: true }),
        (5, CaptureSites::Selection),
    ] {
        let (_, s) = super::lower(source, mode);
        let len = s.map_or(0, |v| v.arm_program.len());
        let omissions = mode == CaptureSites::Publication { omissions: true };
        println!("VECTOR evaluator cl_sites_test_evaluator(tag: {tag}, omissions: {omissions}, size: {len})");
    }
    for size in [10, 1000] {
        let mut source=String::from("component App\n  state busy = true\n  view\n    column disabled=busy\n      :disabled\n        opacity=0.5\n");
        for i in 0..size {
            source.push_str(&format!("      column testId=\"unrelated-{i}\"\n"));
        }
        for mode in [
            CaptureSites::Mapped,
            CaptureSites::WithOmissions,
            CaptureSites::Publication { omissions: false },
            CaptureSites::Publication { omissions: true },
            CaptureSites::Selection,
        ] {
            let (_, s) = super::lower(&source, mode);
            let s = s.unwrap();
            let sel = &s.selections[0];
            let program = s.selection_program.as_ref().unwrap();
            let guards: Vec<_> = sel.guards.iter().map(|g| bytes(program.code(*g))).collect();
            let inputs: Vec<_> = sel
                .inputs
                .iter()
                .map(|(_, _, code)| bytes(program.code(*code)))
                .collect();
            println!(
                "COMPILED {} {} {guards:?} {inputs:?}",
                sel.key,
                bytes(program.code(sel.winner))
            );
            println!("VECTOR lazy cl_sites_test_lazy(size: {size}, nodes: {}, candidates: {}, inputs: {}, entries: {})",s.nodes.len(),sel.candidates.len(),sel.inputs.len(),s.authored_attribute_entries);
        }
    }
    let span = Span::point(3, 4);
    let e = Expr::Number(12., span);
    let cond = Expr::Ident("x".into(), span);
    let row = Choice::row(&e, span);
    let unwritten = Choice::unwritten(span);
    let pair = Choice::choose(cond.clone(), row.clone(), row.clone(), Some("hover"), None).unwrap();
    let all = Choice::choose(cond, pair.clone(), pair, Some("active"), None).unwrap();
    let Expr::Ternary(_, _, no, _) = all.value else {
        panic!()
    };
    let Expr::Ternary(_, l, r, _) = *no else {
        panic!()
    };
    let (Expr::Number(a, _), Expr::Number(b, _)) = (*l, *r) else {
        panic!()
    };
    println!(
        "VECTOR choices cl_sites_test_choice(n: {}, inputs: {}, empty: {}, a: {}, b: {})",
        all.candidates.len(),
        all.inputs.len(),
        unwritten.candidates.len(),
        a.to_bits(),
        b.to_bits()
    );
}
