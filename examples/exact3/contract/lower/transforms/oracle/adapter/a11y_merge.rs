use crate::tx_tree::{atom, render};
use crate::{
    tx_tree::{index, visit_mut, Tree},
    LowerError,
};
use cl_ffi::*;
use contract_syntax::ast::vnext::EnumMatchArm;
use contract_syntax::{Attr, BinOp, Component, Expr, Node, Span, TemplatePart as Part};
use std::collections::BTreeMap;

pub(crate) fn needs_pass(nodes: &[Node]) -> bool {
    let t = Tree::from(nodes, Span::default());
    cl_a11y_merge_needs_pass(&t.data, &t.rows, &t.attrs).unwrap()
}

type Templates = BTreeMap<String, Option<Expr>>;
pub(crate) fn lower_a11y_merge(nodes: &mut [Node]) -> Result<(), Vec<LowerError>> {
    run(nodes, Span::default(), None, 0).map(|_| ())
}
pub(crate) fn lower_a11y_merge_with_templates(
    nodes: &mut [Node],
    templates: Option<&Templates>,
) -> Result<(), Vec<LowerError>> {
    run(nodes, Span::default(), templates, 1).map(|_| ())
}
pub(crate) fn mark_merged_view(nodes: &mut [Node], span: Span) -> Result<(), LowerError> {
    run(nodes, span, None, 2)
        .map(|_| ())
        .map_err(|mut es| es.remove(0))
}
pub(crate) fn component_template(c: &Component) -> Result<Option<Expr>, LowerError> {
    let derives = contract_syntax::inline::resolved_derives(c).map_err(|e| LowerError {
        id: e.id,
        message: e.message,
        span: e.span,
    })?;
    let mut data = vec![];
    let keys: Vec<_> = derives
        .iter()
        .map(|(b, _)| crate::projection::add(&mut data, b.name.as_bytes()))
        .collect();
    let mut ids = vec![0; keys.len()];
    let r = cl_a11y_merge_inputs(&data, &[], &keys, u32::MAX, &mut ids).unwrap();
    let map = ids[..r as u32 as usize]
        .iter()
        .map(|&i| {
            let (binding, expr) = &derives[i as usize];
            (binding.name.clone(), expr.clone())
        })
        .collect();
    let result = run(&mut c.view.clone(), c.span, None, 3).map_err(|mut es| es.remove(0))?;
    Ok(result.map(|e| contract_syntax::inline::subst_values(&e, &map)))
}
fn run(
    nodes: &mut [Node],
    span: Span,
    templates: Option<&Templates>,
    mode: u32,
) -> Result<Option<Expr>, Vec<LowerError>> {
    let mut t = Tree::from(nodes, span);
    let original = index(nodes);
    if let Some(map) = templates {
        let mut names = vec![];
        let mut exprs = vec![];
        for (name, value) in map {
            if let Some(expr) = value {
                names.push(crate::projection::add(&mut t.data, name.as_bytes()));
                exprs.push(expr);
            }
        }
        for (i, n) in original.iter().enumerate() {
            if let Some(Node::Use { args, .. }) = n {
                let first = t.rows[i * 12 + 6] as usize;
                let keys: Vec<_> = (0..args.len()).map(|j| t.attrs[first + j * 4]).collect();
                let mut ids = vec![0; keys.len()];
                let r = cl_a11y_merge_inputs(&t.data, &names, &keys, t.rows[i * 12 + 4], &mut ids)
                    .unwrap();
                if r == 0 {
                    continue;
                }
                let values = ids[..r as u32 as usize]
                    .iter()
                    .map(|&j| {
                        let a = &args[j as usize];
                        (a.name.clone(), a.value.clone())
                    })
                    .collect();
                let value =
                    contract_syntax::inline::subst_values(exprs[(r >> 32) as usize - 1], &values);
                t.rows[i * 12 + 10] = u32::try_from(t.exprs.len()).unwrap();
                if let Expr::Str(text, _) = &value {
                    t.rows[i * 12 + 11] = crate::projection::add(&mut t.data, text.as_bytes());
                }
                t.exprs.push(value);
            }
        }
    }
    let mut frames = vec![0; t.rows.len() / 2];
    let mut dst = vec![0; 64 + t.rows.len() * 4];
    let f = match mode {
        0 => cl_lower_a11y_merge,
        1 => cl_lower_a11y_merge_with_templates,
        2 => cl_a11y_merge_mark_merged_view,
        _ => cl_a11y_merge_component_template,
    };
    loop {
        match f(&t.data, &t.rows, &t.attrs, &mut frames, &mut dst).unwrap() {
            0 => break,
            2 => dst.resize(dst.len() * 2, 0),
            x => panic!("tree projection {x}"),
        }
    }
    let mut errors = vec![];
    let mut edits = vec![vec![]; original.len()];
    let mut exprs: BTreeMap<u32, Expr> = BTreeMap::new();
    let mut arms: BTreeMap<usize, Vec<Expr>> = BTreeMap::new();
    for at in (2..dst[0] as usize).step_by(6) {
        let [op, i, a, b, c, _]: [u32; 6] = dst[at..at + 6].try_into().unwrap();
        let i = i as usize;
        let s = t.spans[i];
        let e = |k| exprs[&k].clone();
        let bx = |k| Box::new(e(k));
        let string = |k| match e(k) {
            Expr::Str(v, _) => v,
            _ => unreachable!(),
        };
        let part = |k| Part::Expr(e(k));

        let value = match op {
            1 => t.exprs[a as usize].clone(),
            2 => Expr::Str(String::new(), s),
            3 => Expr::Template(vec![part(a)], s),
            4 => Expr::Str(render(op, &string(a), &string(b)), s),
            5 | 6 => Expr::Ident(atom(op), s),
            7 => Expr::Binary(BinOp::Eq, bx(a), Box::new(Expr::Str(String::new(), s)), s),
            8 => Expr::Template(vec![Part::Text(render(op, &string(a), "")), part(b)], s),
            9 => Expr::Template(vec![part(a), Part::Text(render(op, "", &string(b)))], s),
            10 => Expr::Template(vec![part(a), Part::Text(atom(op)), part(b)], s),
            11 => Expr::Ternary(bx(a), bx(b), bx(c), s),
            12 | 13 => Expr::Let {
                name: atom(op),
                value: bx(a),
                body: bx(b),
                span: s,
            },
            14 => {
                arms.entry(i).or_default().push(e(b));
                continue;
            }
            15 => {
                let mut values = arms.remove(&i).unwrap().into_iter();
                match original[i].unwrap() {
                    Node::When { cond, .. } => Expr::Ternary(
                        Box::new(cond.clone()),
                        Box::new(values.next().unwrap()),
                        Box::new(values.next().unwrap()),
                        s,
                    ),
                    Node::Match { subject, some, .. } => Expr::Match {
                        subject: Box::new(subject.clone()),
                        var: some.0.clone(),
                        some: Box::new(values.next().unwrap()),
                        none: Box::new(values.next().unwrap()),
                        span: s,
                    },
                    Node::MatchArms {
                        subject,
                        outcome,
                        arms,
                        ..
                    } => Expr::EnumMatch {
                        subject: Box::new(subject.clone()),
                        outcome: outcome.clone(),
                        arms: arms
                            .iter()
                            .zip(values)
                            .map(|(arm, body)| EnumMatchArm {
                                pattern: arm.pattern.clone(),
                                span: arm.span,
                                body,
                            })
                            .collect(),
                        span: s,
                    },
                    _ => unreachable!(),
                }
            }
            16 => match original[i].unwrap() {
                Node::Let { name, value, .. } => Expr::Let {
                    name: name.clone(),
                    value: Box::new(value.clone()),
                    body: bx(a),
                    span: s,
                },
                _ => unreachable!(),
            },
            17 => t.exprs[a as usize].clone(),
            18..=20 => {
                edits[i].push((op, a, b));
                continue;
            }
            21 => {
                let id = [
                    "",
                    "lower-attr-value",
                    "lower-a11y-merge-conflict",
                    "lower-a11y-merge-empty",
                    "lower-a11y-merge-dynamic-list",
                ][a as usize];
                assert!((1..=4).contains(&a));
                let buf = crate::tx_tree::encoded(|dst| cl_a11y_merge_message(a, dst));
                let span = if b == u32::MAX {
                    s
                } else {
                    t.original[b as usize / 4].span
                };
                errors.push(LowerError {
                    id,
                    message: String::from_utf8(buf).unwrap(),
                    span,
                });
                continue;
            }
            _ => unreachable!(),
        };
        exprs.insert(u32::try_from(at).unwrap(), value);
    }
    visit_mut(nodes, &mut 0, &mut |i, node| {
        if let Node::Element { attrs, span, .. } = node {
            for &(op, a, b) in &edits[i] {
                match op {
                    18 => attrs.push(Attr {
                        name: atom(18),
                        value: Expr::Str(atom(19), *span),
                        span: *span,
                        written: false,
                    }),
                    19 => {
                        attrs.remove(((a - t.rows[i * 12 + 6]) / 4) as usize);
                    }
                    20 => attrs.push(Attr {
                        name: atom(20),
                        value: exprs[&b].clone(),
                        span: t.original[a as usize / 4].span,
                        written: false,
                    }),
                    _ => unreachable!(),
                }
            }
        }
    });
    if errors.is_empty() {
        Ok(exprs.remove(&dst[1]))
    } else {
        Err(errors)
    }
}
