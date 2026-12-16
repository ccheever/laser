//! ABI conversions for authoring diagnostics.
use crate::{LowerError, dataset, diagnostics_rows::*, native, states, tags, theme, values};
use contract_syntax::{Attr, Expr, File, Node, Span};
use exact_kernel_style::StyleId;
use std::collections::BTreeMap;
type Views = BTreeMap<String, crate::DeclaredView>;
fn error(bytes: &[u8], span: Span) -> LowerError {
    let (id, body) = std::str::from_utf8(bytes)
        .unwrap()
        .split_once('\0')
        .unwrap();
    let id = match id {
        "lower-unknown-tag" => "lower-unknown-tag",
        "lower-unknown-attr" => "lower-unknown-attr",
        "lower-attr-value" => "lower-attr-value",
        _ => panic!("{id}"),
    };
    LowerError {
        id,
        message: body.to_string(),
        span,
    }
}
pub(crate) fn unknown_tag(tag: &str, span: Span) -> LowerError {
    error(&call(3, tag.as_bytes()), span)
}
pub(crate) fn unknown_attr(tag: &str, a: &Attr) -> LowerError {
    error(&call(2, &attribute(tag, a, None)), a.span)
}
pub(crate) fn attr_refusal(tag: &str, a: &Attr, replacement: Option<&str>) -> LowerError {
    error(&call(2, &attribute(tag, a, Some(replacement))), a.span)
}
pub(crate) fn active_migration_hint(name: &str, target: &str) -> String {
    String::from_utf8(call(7, &pair(name, target))).unwrap()
}
fn optional(op: u32, name: &str) -> Option<String> {
    let d = call(op, name.as_bytes());
    (!d.is_empty()).then(|| String::from_utf8(d).unwrap())
}
pub(crate) fn css_hint(name: &str) -> Option<String> {
    optional(4, name)
}
pub(crate) fn fragmentation(name: &str) -> Option<String> {
    optional(5, name)
}
pub(crate) fn react_native(name: &str) -> Option<String> {
    optional(6, name)
}
pub(crate) fn inset_conflict(attrs: &[Attr]) -> Option<LowerError> {
    let b = call(8, &Tree::inset(attrs));
    (!b.is_empty()).then(|| error(&b[4..], attrs[read(&b) - 1].span))
}

/// Check all authored components.
pub fn lint(file: &File) -> Vec<LowerError> {
    run(9, file, None)
}
/// Check all components with a package view table.
pub fn lint_with_views(file: &File, views: &Views) -> Vec<LowerError> {
    run(10, file, Some(views))
}
/// Check literal values in unused components.
pub fn lint_unused(file: &File) -> Vec<LowerError> {
    run(11, file, None)
}
/// Check unused components with optional package views.
pub fn lint_unused_with_views(file: &File, views: Option<&Views>) -> Vec<LowerError> {
    run(12, file, views)
}

type Cx = crate::cx::LowerCx;
fn target(name: &str, e: &Expr) -> u32 {
    match tags::attr_valued(name, e) {
        None => 1,
        Some(tags::AttrTarget::Styles(rows)) => {
            2 + match rows {
                [one] => (*one as u32) << 8,
                _ => 0,
            }
        }
        Some(tags::AttrTarget::Flex) => 3,
        Some(tags::AttrTarget::Shorthand) => 4,
        _ => 0,
    }
}
fn state(a: &Attr) -> (Attr, Option<LowerError>) {
    let Some((state, name)) = contract_syntax::state::state_of(&a.name) else {
        return (a.clone(), None);
    };
    let written = Attr {
        name: name.into(),
        ..a.clone()
    };
    let err = states::refusal(state, &written, false);
    (
        Attr {
            name: states::checked_as(state, name),
            ..written
        },
        err,
    )
}

fn project<'a>(
    t: &mut Tree<'a>,
    nodes: &'a [Node],
    coerced: &mut impl Iterator<Item = &'a Vec<Attr>>,
    cx: &Cx,
    catalog: &Cx,
    inherited: &[(String, exact_forma::Kind)],
) {
    for node in nodes {
        let i = t.node(node);
        if let Node::Element { tag, attrs, .. } = node {
            t.rows[i][10] = native::is_module_tag(tag).into();
            let projected = coerced.next().unwrap();
            assert_eq!(attrs.len(), projected.len());
            for (raw, a) in attrs.iter().zip(projected) {
                let (checked, err) = state(a);
                let mut flags = u32::from(native::leftover(tag, a));
                flags |= u32::from(native::declared(catalog, tag, a)) << 1;
                flags |= u32::from(native::refused(cx, tag, a).is_some()) << 2;
                flags |= u32::from(dataset::paint_part(&a.name)) << 3;
                flags |= u32::from(dataset::word(&a.name).is_some()) << 4;
                flags |= u32::from(err.is_some()) << 5;
                flags |= u32::from(matches!(raw.value, Expr::Number(..) | Expr::Str(..))) << 7;
                let id = t.open(20, &a.name, a.span, flags, target(&checked.name, &a.value));
                t.attrs[id] = Some(a);
                t.expr(&a.value);
                t.leaf(65, &checked.name, a.span, 0, 0);
                for (n, k) in inherited {
                    t.leaf(
                        66,
                        n,
                        a.span,
                        u32::from(theme::unsaid_kind(*k, &checked)),
                        0,
                    );
                }
                let mut leaves = vec![];
                theme::literal_leaves(&a.value, &mut leaves);
                for (s, span) in leaves {
                    let token = theme::words(&s).any(exact_kernel_style::style::theme::names);
                    let k = target(&checked.name, &Expr::Str(s.clone(), span));
                    t.leaf(31, &s, span, u32::from(token), k);
                }
                t.close();
            }
        }
        for (list, binds) in node.scoped_child_lists() {
            t.open(14, "", node.span(), 0, 0);
            for name in binds.iter() {
                t.leaf(15, name, node.span(), 0, 0);
            }
            project(t, list, coerced, cx, catalog, inherited);
            t.close();
        }
        t.close();
    }
}

fn check(cx: &Cx, a: &Attr, rows: &[StyleId]) -> Result<(), LowerError> {
    values::check_style_value(
        cx,
        a,
        rows,
        &contract_types::Ty::Unknown,
        &[],
        &Default::default(),
        &Default::default(),
    )
}
fn syntax(t: &Tree, i: usize) -> Expr {
    if let Some(e) = t.exprs[i] {
        return e.clone();
    }
    let row = t.rows[i];
    assert_eq!(row[0], 31);
    let at = row[3] as usize;
    Expr::Str(
        String::from_utf8(t.text[at..at + row[4] as usize].to_vec()).unwrap(),
        t.spans[i],
    )
}
fn resume(code: usize, response: u32) -> usize {
    let mut t = Tree::new();
    t.rows[0][10] = word(code);
    t.rows[0][11] = response;
    read(&call(27, &t.pack()))
}
fn shown(message: &str, params: &[crate::params::ParamToken]) -> String {
    let mut data = vec![];
    for p in params {
        data.extend(word(p.token.len()).to_le_bytes());
        data.extend(word(p.full.len()).to_le_bytes());
        data.extend(p.token.as_bytes());
        data.extend(p.full.as_bytes());
    }
    let mut slots = vec![0; 5 * (2 * params.len() + 1)];
    let mut lengths = vec![0; params.len()];
    let mut bytes = vec![0; message.len().max(64)];
    loop {
        let n = cd_ffi::cl_params_shown(
            message.as_bytes(),
            &data,
            &mut slots,
            &mut lengths,
            &mut bytes,
        )
        .unwrap();
        if n != u32::MAX {
            bytes.truncate(n as usize);
            return String::from_utf8(bytes).unwrap();
        }
        bytes.resize(
            capacity(bytes.len()).expect("parameter output capacity exhausted"),
            0,
        );
    }
}
pub(crate) fn run(op: u32, file: &File, views: Option<&Views>) -> Vec<LowerError> {
    let mut cx = Cx::default();
    let mut catalog = Cx::default();
    if let Some(v) = views {
        catalog.declared_views = v.clone();
        if matches!(op, 10 | 12) {
            cx.declared_views = v.clone();
        }
    }
    theme::bind_axes(&mut cx, file);
    let (_theme, inherited) = theme::lint_scope(&mut cx, file);
    let mut t = Tree::new();
    for u in &file.uses {
        t.open(61, &u.path, Span::default(), 0, 0);
        for n in &u.names {
            t.leaf(64, n.local(), Span::default(), 0, 0);
        }
        t.close();
    }
    let coerced: Vec<_> = file
        .components
        .iter()
        .flat_map(|c| Node::walk(&c.view))
        .filter_map(|n| match n {
            Node::Element { tag, attrs, .. } => {
                Some(crate::svg::coerce_lengths(tag, false, attrs).unwrap_or_else(|| attrs.clone()))
            }
            _ => None,
        })
        .collect();
    let mut iter = coerced.iter();
    for (index, c) in file.components.iter().enumerate() {
        t.open(
            60,
            &c.name,
            c.span,
            word(index),
            u32::from(!c.anatomy.is_empty()),
        );
        for p in c.props.iter().chain(&c.injects) {
            t.leaf(62, &p.name, c.span, 0, 0);
        }
        for b in &c.derives {
            t.open(63, &b.name, b.span, 0, 0);
            t.expr(&b.expr);
            t.close();
        }
        project(&mut t, &c.view, &mut iter, &cx, &catalog, &inherited);
        t.close();
    }
    assert!(iter.next().is_none());
    let requests = call(op, &t.pack());
    let mut errors = vec![];
    let mut filter = Tree::new();
    let mut arms: Vec<Expr> = vec![];

    for req in requests.chunks_exact(12) {
        let (code, i, j) = (read(req), read(&req[4..]), read(&req[8..]));
        let span = t.spans[i];
        let tag = |id: usize| match t.nodes[id].unwrap() {
            Node::Element { tag, .. } => tag.as_str(),
            _ => unreachable!(),
        };
        let attr = || t.attrs[i].unwrap();
        let parent = || tag(t.rows[i][2] as usize);
        let checked = || Attr {
            value: syntax(&t, j),
            ..state(attr()).0
        };
        match code {
            1 => errors.push(unknown_tag(tag(i), span)),
            2 => errors.push(unknown_attr(parent(), &checked())),
            3 => errors.push(error(&call(15, &Tree::new().pack()), span)),
            4 => errors.extend(native::refused(&cx, parent(), attr())),
            5 => errors.extend(dataset::refused(attr())),
            6 => {
                let a = checked();
                let Some(tags::AttrTarget::Styles(rows)) = tags::attr_valued(&a.name, &a.value)
                else {
                    unreachable!()
                };
                errors.extend(check(&cx, &a, rows).err());
            }
            7 | 8 => {
                let a = Attr {
                    value: arms.pop().unwrap(),
                    ..state(attr()).0
                };
                let mut next = code;
                if code == 8 {
                    let reply = crate::type_tokens::tokens_named(
                        &cx,
                        &a,
                        exact_forma::Kind::Type,
                        &[],
                        &Default::default(),
                        false,
                    );
                    let status = match reply {
                        Err(e) => {
                            errors.push(e);
                            2
                        }
                        Ok(Some(_)) => 1,
                        Ok(None) => 0,
                    };
                    next = resume(code, status);
                }
                if next == 7 {
                    errors.extend(crate::shorthands::component(&a.value, &a.name, 0).err())
                }
            }
            9 => errors.extend(state(attr()).1),
            10 => errors.extend(crate::anatomy::check(
                &file.components[t.rows[i][10] as usize],
                file,
            )),
            11 => {
                filter.leaf(70, "", span, 0, 0);
            }
            12 => errors.extend(crate::anatomy::platform(file)),
            15 => {
                let mut next = code;
                while next != 0 {
                    let a = checked();
                    let index = next - 15;
                    let id = [StyleId::FlexGrow, StyleId::FlexShrink, StyleId::FlexBasis][index];
                    let reply = values::flex_component(&a.value, index)
                        .and_then(|value| check(&cx, &Attr { value, ..a }, &[id]));
                    next = resume(next, reply.is_err().into());
                    errors.extend(reply.err());
                }
            }
            20 => arms.push(syntax(&t, i)),
            21 => {
                let b = Box::new(arms.pop().unwrap());
                let a = Box::new(arms.pop().unwrap());
                arms.push(match syntax(&t, i) {
                    Expr::Ternary(cond, ..) => Expr::Ternary(cond, a, b, span),
                    Expr::Match { subject, var, .. } => Expr::Match {
                        subject,
                        var,
                        some: a,
                        none: b,
                        span,
                    },
                    _ => unreachable!(),
                });
            }
            _ => panic!("{code}"),
        }
    }
    assert!(arms.is_empty());
    for e in &errors {
        filter.leaf(71, e.id, e.span, 0, 0);
    }
    let params = crate::params::tokens(file);
    call(if op > 10 { 14 } else { 13 }, &filter.pack())
        .chunks_exact(4)
        .map(|id| {
            let e = &errors[read(id)];
            LowerError {
                id: e.id,
                message: shown(&e.message, &params),
                span: e.span,
            }
        })
        .collect()
}
