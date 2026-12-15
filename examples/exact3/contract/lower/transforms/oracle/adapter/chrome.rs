use crate::{
    projection::add,
    tx_tree::{index, visit_mut, Tree},
    LowerError,
};
use cl_ffi::*;
use contract_syntax::{Attr, BinOp, Expr, File, Node, Span, TemplatePart};

pub(crate) fn needs_pass(file: &File) -> bool {
    let n = file.names.vnext().map_or(0, |v| v.chrome.len());
    cl_chrome_needs_pass(&vec![0; n * 5]).unwrap()
}
fn condition(data: &mut Vec<u8>, e: &Expr, c: &mut Vec<u32>) {
    let start = c.len();
    let (kind, payload) = match e {
        Expr::Binary(BinOp::And, ..) => (1, 0),
        Expr::Binary(BinOp::Eq, ..) => (2, 0),
        Expr::Member(_, field, _) if field == "name" => (3, 0),
        Expr::Str(s, _) => (4, add(data, s.as_bytes())),
        _ => (0, 0),
    };
    c.extend([kind, 0, payload]);
    for child in e.operands() {
        condition(data, child, c);
    }
    c[start + 1] = c.len().try_into().unwrap();
}
pub(crate) fn lower_chrome(view: &mut [Node], file: &File) -> Result<(), Vec<LowerError>> {
    let mut t = Tree::from(view, Span::default());
    let mut decls = vec![];
    let entries: Vec<_> = file
        .names
        .vnext()
        .into_iter()
        .flat_map(|vn| vn.chrome.iter())
        .collect();
    for (name, d) in &entries {
        let tab = match d.tab_bar {
            None => 0,
            Some(Expr::Bool(true, _)) => 1,
            Some(Expr::Bool(false, _)) => 2,
            _ => 3,
        };
        let optional = |v: &Option<Expr>| if v.is_some() { 0 } else { u32::MAX };
        decls.extend([
            add(&mut t.data, name.as_bytes()),
            d.scroll_edge_primary as u32,
            optional(&d.title),
            optional(&d.bar),
            tab,
        ]);
    }
    let mut routes = vec![];
    let mut names = vec![];
    let mut slot = "";
    if let Some(r) = &file.routes {
        slot = &r.slot;
        for row in &r.rows {
            if let Some(comp) = &row.component {
                names.push(row.name.as_str());
                routes.extend([
                    add(&mut t.data, comp.as_bytes()),
                    add(&mut t.data, row.name.as_bytes()),
                ]);
            }
        }
    }
    let original = index(view);
    for (i, node) in original.iter().enumerate() {
        match node {
            Some(Node::Each { list, .. }) => {
                t.rows[i * 12 + 10] = if crate::routes::is_stack_list(list, slot) {
                    1
                } else if matches!(list, Expr::Member(obj,field,_) if field=="tabs" && matches!(obj.as_ref(),Expr::Ident(s,_) if s==slot))
                {
                    2
                } else {
                    0
                };
            }
            Some(Node::When { cond, .. }) => {
                let mut c = vec![];
                condition(&mut t.data, cond, &mut c);
                t.rows[i * 12 + 10] = cl_chrome_route_arm(&c).unwrap();
            }
            Some(Node::Element { attrs, .. }) => {
                t.rows[i * 12 + 11] = u32::from(
                    crate::overflow::Overflow::of(attrs, "scroll").scrolls_y() != Some(false),
                );
            }
            _ => {}
        }
    }
    let mut scratch = vec![0; original.len() + names.len()];
    let mut dst = vec![0; 128 + t.rows.len() * 3];
    loop {
        match cl_lower_chrome(
            &t.data,
            &t.rows,
            &t.attrs,
            &decls,
            &routes,
            file.routes.is_some(),
            &mut scratch,
            &mut dst,
        )
        .unwrap()
        {
            0 => break,
            2 => dst.resize(dst.len() * 2, 0),
            x => panic!("invalid projection {x}"),
        }
    }
    let mut changes = vec![vec![]; original.len()];
    let mut heads = vec![None; original.len()];
    let mut ids = vec![None; original.len()];
    let mut errors = vec![];
    let mut condition = None;
    let mut first = None;
    let mut remove = vec![None; original.len()];
    for row in dst[2..dst[0] as usize].chunks_exact(6) {
        let [op, i, a, b, c, _]: [u32; 6] = row.try_into().unwrap();
        let i = i as usize;
        let s = t.spans[i];
        let attr = |name: &str, value, span| Attr {
            name: name.into(),
            value,
            span,
            written: false,
        };
        let decl = |d: u32| entries[d as usize / 5].1;
        match op {
            30 => {
                let Node::Each { var, .. } = original[a as usize].unwrap() else {
                    unreachable!()
                };
                let value = Expr::Template(
                    vec![
                        TemplatePart::Text("primary-scroll-".into()),
                        TemplatePart::Expr(Expr::Member(
                            Box::new(Expr::Ident(var.clone(), s)),
                            "id".into(),
                            s,
                        )),
                    ],
                    s,
                );
                ids[i] = Some(value.clone());
                changes[i].push(attr("id", value, s));
            }
            31 => {
                let value = if c == u32::MAX {
                    ids[b as usize].clone().unwrap()
                } else {
                    t.original[c as usize / 4].value.clone()
                };
                changes[i].push(attr("navigationScroll", value, decl(a).span));
            }
            32 => {
                let title = decl(a).title.clone().unwrap();
                heads[i] = Some(Node::Element {
                    tag: "head".into(),
                    positional: vec![],
                    attrs: vec![Attr {
                        name: "title".into(),
                        span: title.span(),
                        value: title,
                        written: true,
                    }],
                    children: vec![],
                    span: decl(a).span,
                    instance: t.rows[i * 12 + 5],
                });
            }
            33 => changes[i].push(attr(
                "navigationBar",
                decl(a).bar.clone().unwrap(),
                decl(a).span,
            )),
            34 => {
                let span = *first.get_or_insert(decl(a).tab_bar.as_ref().unwrap().span());
                let top = Expr::Call("top".into(), vec![Expr::Ident(slot.into(), span)], span);
                let name = Expr::Member(Box::new(top), "name".into(), span);
                let eq = Expr::Binary(
                    BinOp::Eq,
                    Box::new(name),
                    Box::new(Expr::Str(names[b as usize].into(), span)),
                    span,
                );
                condition = Some(match condition {
                    None => eq,
                    Some(prev) => Expr::Binary(BinOp::Or, Box::new(prev), Box::new(eq), span),
                });
            }
            35 => {
                let base = if b == u32::MAX {
                    Expr::Str(if c == 1 { "flex" } else { "block" }.into(), s)
                } else {
                    remove[i] = Some((b - t.rows[i * 12 + 6]) as usize / 4);
                    t.original[b as usize / 4].value.clone()
                };
                let value = Expr::Ternary(
                    Box::new(condition.clone().unwrap()),
                    Box::new(Expr::Str("none".into(), s)),
                    Box::new(base),
                    s,
                );
                changes[i].push(attr("display", value, s));
            }
            39 => {
                let id = [
                    "",
                    "lower-chrome-non-route",
                    "lower-chrome-non-route",
                    "lower-chrome-tab-bar-literal",
                    "lower-chrome-root",
                    "lower-chrome-no-scroll",
                    "lower-chrome-tab-bar-conflict",
                    "lower-chrome-tab-bar-unwired",
                ][a as usize];
                let comp = if a <= 2 {
                    entries[b as usize / 5].0.as_bytes()
                } else {
                    &[]
                };
                let span = match a {
                    3 => decl(b).tab_bar.as_ref().unwrap().span(),
                    6 => t.original[b as usize / 4].value.span(),
                    7 => first.unwrap(),
                    _ => decl(b).span,
                };
                let mut buf = vec![0; 256 + comp.len() * 2];
                let n = cl_chrome_message(a, comp, &mut buf).unwrap();
                errors.push(LowerError {
                    id,
                    message: String::from_utf8(buf[..n as usize].to_vec()).unwrap(),
                    span,
                });
            }
            _ => unreachable!(),
        }
    }
    visit_mut(view, &mut 0, &mut |i, node| {
        if let Node::Element {
            attrs, children, ..
        } = node
        {
            if let Some(j) = remove[i] {
                attrs.remove(j);
            }
            attrs.append(&mut changes[i]);
            if let Some(h) = heads[i].take() {
                children.insert(0, h);
            }
        }
    });
    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors)
    }
}
