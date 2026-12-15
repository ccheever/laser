#[path = "terms.rs"]
mod terms;
use crate::tx_tree::{atom, render};
use crate::{
    tx_tree::{visit_mut, Tree},
    LowerError,
};
use cl_ffi::*;
use contract_syntax::{Attr, Expr, Node, Span, StyleDecl, TemplatePart};

fn project(attrs: &[Attr]) -> Tree {
    let mut t = Tree::default();
    for a in attrs {
        t.put(a);
    }
    t
}
fn untyped(e: &mut Expr, keep: bool) {
    while let Expr::Typed(inner, ty, _) = e {
        if cl_swipe_rows_erase(true, keep, ty.contains_enum()).unwrap() {
            *e = *inner.clone();
        } else {
            break;
        }
    }
    for op in e.operands_mut() {
        untyped(op, keep);
    }
}
fn literal(id: u32, at: Span) -> Attr {
    let mut buf = [0; 96];
    let n = cl_swipe_rows_literal(id % 30, &mut buf).unwrap();
    let (name, s) = std::str::from_utf8(&buf[..n as usize])
        .unwrap()
        .split_once('\0')
        .unwrap();
    let name = if id >= 30 {
        render(27, name, "")
    } else {
        name.into()
    };
    let value = match id % 30 {
        2 | 11 | 12 => Expr::Number(s.parse().unwrap(), at),
        7 => Expr::Bool(s.parse().unwrap(), at),
        _ => Expr::Str(s.into(), at),
    };
    Attr {
        name,
        value,
        span: at,
        written: false,
    }
}
fn decode(rows: &[u32], attrs: &[Attr], span: Span) -> Vec<Attr> {
    rows.iter()
        .map(|&id| {
            if id >= 100 {
                attrs[(id - 100) as usize].clone()
            } else {
                literal(id, span)
            }
        })
        .collect()
}
pub(crate) fn stray(attrs: &[Attr]) -> Option<Vec<Attr>> {
    let t = project(attrs);
    let mut dst = vec![0; attrs.len()];
    let n = cl_swipe_rows_stray(&t.data, &t.attrs, &mut dst).unwrap();
    (n != 0).then(|| {
        dst[..n as usize - 1]
            .iter()
            .map(|&i| attrs[i as usize].clone())
            .collect()
    })
}
type Style<'a> = dyn Fn(&Node, bool) -> Node + 'a;
fn swiped(n: &Node, row: &Style<'_>, span: Span) -> (Node, Vec<Attr>) {
    let mut styled = row(n, true);
    let Node::Element { attrs, .. } = &mut styled else {
        unreachable!()
    };
    let t = project(attrs);
    let mut buf = vec![0; attrs.len() + 4];
    let n = cl_swipe_rows_swiped(&t.data, &t.attrs, &mut buf).unwrap();
    let cut = buf[0] as usize;
    let outer = decode(&buf[cut..n as usize], attrs, span);
    *attrs = decode(&buf[1..cut], attrs, span);
    (styled, outer)
}
fn cell(node: &Node, row: Option<&Style<'_>>) -> Node {
    let Node::Element {
        attrs,
        span,
        instance,
        ..
    } = node
    else {
        return node.clone();
    };
    let t = project(attrs);
    let mut buf = vec![0; attrs.len() + 34];
    let n = cl_swipe_rows_parts(&t.data, &t.attrs, row.is_some(), &mut buf).unwrap();
    if n == 0 {
        return node.clone();
    }
    let [del, disabled, test, id, content_end, button_end]: [u32; 6] = buf[..6].try_into().unwrap();
    let at = attrs[del as usize].span;
    let mut content = node.clone();
    let Node::Element { attrs: inner, .. } = &mut content else {
        unreachable!()
    };
    *inner = decode(&buf[6..content_end as usize], attrs, *span);
    let name = if id == u32::MAX {
        literal(5, *span).value
    } else {
        attrs[id as usize].value.clone()
    };
    let (content, mut outer) = match row {
        Some(f) => swiped(&content, f, *span),
        None => (content, vec![]),
    };
    let implied = |name: &str, value, span| Attr {
        name: name.into(),
        value,
        span,
        written: false,
    };
    let mut button = vec![];
    for &op in &buf[content_end as usize..button_end as usize] {
        button.push(match op {
            24 => implied(&atom(24), attrs[del as usize].value.clone(), at),
            25 => Attr {
                span: at,
                ..attrs[disabled as usize].clone()
            },
            26..=28 => {
                let e = attrs[test as usize].value.clone();
                let sp = e.span();
                let tail = TemplatePart::Text(atom(26));
                let value = match (op, e) {
                    (26, Expr::Str(s, _)) => Expr::Str(render(26, &s, ""), sp),
                    (27, Expr::Template(mut parts, _)) => {
                        parts.push(tail);
                        Expr::Template(parts, sp)
                    }
                    (28, e) => Expr::Template(vec![TemplatePart::Expr(e), tail], sp),
                    _ => unreachable!(),
                };
                implied(&atom(25), value, at)
            }
            _ => literal(op, at),
        });
    }
    for &op in &buf[button_end as usize..n as usize] {
        outer.push(if op == 29 {
            implied(&atom(29), name.clone(), *span)
        } else {
            literal(op, *span)
        });
    }
    let element = |tag: &str, positional, attrs, children, span| Node::Element {
        tag: tag.into(),
        positional,
        attrs,
        children,
        span,
        instance: *instance,
    };
    let text = element(&atom(43), vec![literal(8, at).value], vec![], vec![], at);
    let action = element(&atom(44), vec![], button, vec![text], at);
    element(&atom(45), vec![], outer, vec![content, action], *span)
}
pub(crate) fn grouped(node: &Node, row: &Style<'_>) -> Node {
    let mut t = Tree::from(std::slice::from_ref(node), node.span());
    let mut offsets = vec![0];
    let mut exprs = vec![];
    for e in &t.exprs {
        terms::project(e, &mut t.data, &mut exprs);
        offsets.push(exprs.len().try_into().unwrap());
    }
    assert_eq!(
        cl_swipe_rows_identity(&t.data, &t.rows, &exprs, &offsets, &mut t.attrs).unwrap(),
        0
    );
    let mut dst = vec![0; t.spans.len()];
    let status = cl_swipe_rows_grouped(
        &t.data,
        &t.rows,
        &t.attrs,
        &mut vec![0; t.spans.len()],
        &mut dst,
    )
    .unwrap();
    match status {
        0 => return row(node, false),
        1 => return cell(node, Some(row)),
        2 => {}
        _ => unreachable!(),
    }
    let mut result = node.clone();
    let span = node.span();
    let mut outer = vec![
        literal(dst[0], span),
        literal(dst[1], span),
        literal(34, span),
    ];
    visit_mut(std::slice::from_mut(&mut result), &mut 0, &mut |i, n| {
        if i >= 2 && dst[i] == 1 {
            let (content, rows) = swiped(n, row, span);
            *n = content;
            outer.extend(rows);
        }
    });
    let Node::Element { attrs, .. } = &mut result else {
        unreachable!()
    };
    *attrs = order(outer, attrs, true);
    result
}
pub(crate) fn cells(children: &[Node]) -> Option<Vec<Node>> {
    let t = Tree::from(children, Span::default());
    let mut work = vec![0; t.spans.len()];
    let status = cl_swipe_rows_cells(&t.data, &t.rows, &t.attrs, &mut work).unwrap();
    if status == 0 {
        return None;
    }
    assert_eq!(status, 1);
    let mut dst = children.to_vec();
    visit_mut(&mut dst, &mut 0, &mut |i, n| {
        if work[i] == 4 {
            *n = cell(n, None)
        }
    });
    Some(dst)
}

fn drawn(attrs: &[Attr], styles: &[StyleDecl]) -> Vec<Attr> {
    let mut attrs = attrs.to_vec();
    for a in &mut attrs {
        untyped(&mut a.value, true);
    }
    let (mut sheet, rest) = crate::grouped::split(&attrs);
    let own = rest.as_deref().unwrap_or(&attrs);
    let style = |name: &str| {
        styles
            .iter()
            .find(|s| s.name == name)
            .map(|s| s.attrs.as_slice())
    };
    if let Ok(Some((_, rows))) = crate::class::rows(own, &style, &[]) {
        sheet.extend(rows);
    }
    order(sheet, own, false)
}
fn order(mut rows: Vec<Attr>, own: &[Attr], outer: bool) -> Vec<Attr> {
    let at = rows.len().try_into().unwrap();
    rows.extend_from_slice(own);
    let t = project(&rows);
    let mut dst = vec![0; rows.len()];
    let n = cl_swipe_rows_order(&t.data, &t.attrs, at, outer, &mut dst).unwrap();
    dst[..n as usize]
        .iter()
        .map(|&i| rows[i as usize].clone())
        .collect()
}
fn message(code: u32, span: Span) -> LowerError {
    let id = [
        "",
        "lower-delete-row",
        "lower-list-section",
        "lower-row-delete-button",
    ][code as usize];
    let mut dst = [0; 1024];
    let n = cl_swipe_rows_message(code, &mut dst).unwrap();
    LowerError {
        id,
        message: String::from_utf8(dst[..n as usize].to_vec()).unwrap(),
        span,
    }
}
fn walk(
    nodes: &mut [Node],
    styles: &[StyleDecl],
    ctx: u32,
    warn: bool,
    errors: &mut Vec<(u32, Span)>,
) {
    let mut slots: Vec<_> = nodes.iter_mut().map(Some).collect();
    let mut frames = vec![0; 4];
    let mut first = 0;
    let mut context = ctx;
    loop {
        let end = u32::try_from(slots.len()).unwrap();
        let request = cl_swipe_rows_visit(first, end, context, &mut frames).unwrap();
        if request == u64::MAX {
            break;
        }
        if request == u64::MAX - 1 {
            frames.resize(frames.len() * 2, 0);
            continue;
        }
        let node = slots[request as u32 as usize].take().unwrap();
        let ctx = (request >> 32) as u32;
        let kind = crate::tx_tree::kind(node);
        let mut next;
        if let Node::Element {
            attrs, tag, span, ..
        } = node
        {
            let sp = *span;
            let t = project(attrs);
            let step =
                cl_expand_row_deletes(&t.data, &t.attrs, tag.as_bytes(), ctx, kind, warn).unwrap();
            if warn && step & 64 != 0 {
                errors.push((1, attrs.iter().find(|a| a.name == "delete").unwrap().span));
            }
            if step & 32 != 0 {
                *node = grouped(node, &|n, swiped| {
                    crate::grouped::row(
                        n,
                        false,
                        swiped,
                        crate::grouped::ClassRows {
                            rows: &|attrs| {
                                crate::class::rows(
                                    attrs,
                                    &|name| {
                                        styles
                                            .iter()
                                            .find(|s| s.name == name)
                                            .map(|s| s.attrs.as_slice())
                                    },
                                    &[],
                                )
                            },
                            without_inherited: &|_| None,
                            cx: None,
                        },
                    )
                });
            } else if step & 16 != 0 {
                *node = cell(node, None);
            }
            let Node::Element {
                attrs,
                tag,
                children,
                ..
            } = node
            else {
                unreachable!()
            };
            let list = tag == "list";
            let all = if list {
                drawn(attrs, styles)
            } else {
                attrs.clone()
            };
            let style = if list {
                match crate::grouped::style(tag, &all) {
                    Ok(None) => 0,
                    Ok(Some(_)) => 1,
                    Err(_) => 2,
                }
            } else {
                0
            };
            let t = project(&all);
            next = cl_swipe_rows_unplaced(
                &t.data,
                &t.attrs,
                tag.as_bytes(),
                ctx,
                step,
                style,
                list && crate::cells::rows(tag, &all, children, false),
                list && crate::cells::sectioned(children),
                list && crate::cells::rows(tag, &all, &[], style == 1),
            )
            .unwrap();
            if warn && next & 16 != 0 {
                errors.push((2, sp));
            }
            if warn && next & 32 != 0 {
                errors.push((3, sp));
            }
            next &= 15;
            if !warn {
                if let Some(kept) = stray(attrs) {
                    *attrs = kept;
                }
            }
        } else {
            next = cl_expand_row_deletes(&[], &[], &[], ctx, kind, warn).unwrap();
        }
        first = end;
        context = next;
        for list in node.child_lists_mut() {
            slots.extend(list.iter_mut().map(Some));
        }
    }
}
/// Expand row deletes in the syntax view.
pub fn expand_row_deletes(view: &[Node], styles: &[StyleDecl]) -> Vec<Node> {
    let mut dst = view.to_vec();
    walk(&mut dst, styles, 0, false, &mut vec![]);
    dst
}
pub(crate) fn unplaced(view: &[Node], styles: &[StyleDecl]) -> Vec<LowerError> {
    let mut errors = vec![];
    walk(&mut view.to_vec(), styles, 0, true, &mut errors);
    let mut rows = vec![];
    for &(code, s) in &errors {
        rows.extend([code, s.source_id, s.line, s.col, s.end_col]);
    }
    let mut dst = vec![0; errors.len()];
    let n = cl_swipe_rows_warnings(&rows, &mut vec![0; errors.len() * 2 + 1], &mut dst).unwrap();
    dst[..n as usize]
        .iter()
        .map(|&i| {
            let (code, span) = errors[i as usize];
            message(code, span)
        })
        .collect()
}
