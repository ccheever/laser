use crate::tx_tree::atom;
use crate::{
    projection::{self, add},
    tx_tree::{index, visit_mut, Tree},
    LowerError,
};
use cl_ffi::*;
use contract_syntax::{Attr, BinOp, Expr, File, Node, Span, TemplatePart};

pub(crate) fn needs_pass(file: &File) -> bool {
    let n = file.names.vnext().map_or(0, |v| v.chrome.len());
    cl_chrome_needs_pass(&vec![0; n * 5]).unwrap()
}
#[path = "chrome_input.rs"]
pub(crate) mod chrome_input;
use chrome_input::*;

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
                let mut c = vec![];
                expression(&mut t.data, list, &mut c);
                t.rows[i * 12 + 10] = cl_chrome_loop(&t.data, &c, slot.as_bytes()).unwrap();
            }
            Some(Node::When { cond, .. }) => {
                let mut c = vec![];
                expression(&mut t.data, cond, &mut c);
                t.rows[i * 12 + 10] = cl_chrome_route_arm(&t.data, &c).unwrap();
            }
            Some(Node::Element { attrs, .. }) => {
                let c = overflow_input(&mut t.data, attrs);
                let value = cl_chrome_vertical(&t.data, &c).unwrap();
                assert!(value <= 1);
                t.rows[i * 12 + 11] = value;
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
    let mut exprs = std::collections::BTreeMap::<u32, Expr>::new();
    let mut remove = vec![None; original.len()];
    for (ordinal, row) in dst[2..dst[0] as usize].chunks_exact(6).enumerate() {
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
                        TemplatePart::Text(atom(30)),
                        TemplatePart::Expr(Expr::Member(
                            Box::new(Expr::Ident(var.clone(), s)),
                            atom(37),
                            s,
                        )),
                    ],
                    s,
                );
                ids[i] = Some(value.clone());
                changes[i].push(attr(&atom(37), value, s));
            }
            31 => {
                let value = if c == u32::MAX {
                    ids[b as usize].clone().unwrap()
                } else {
                    t.original[c as usize / 4].value.clone()
                };
                changes[i].push(attr(&atom(31), value, decl(a).span));
            }
            32 => {
                let title = decl(a).title.clone().unwrap();
                heads[i] = Some(Node::Element {
                    tag: atom(32),
                    positional: vec![],
                    attrs: vec![Attr {
                        name: atom(38),
                        span: title.span(),
                        value: title,
                        written: true,
                    }],
                    children: vec![],
                    span: decl(a).span,
                    instance: t.rows[i * 12 + 5],
                });
            }
            33 => changes[i].push(attr(&atom(33), decl(a).bar.clone().unwrap(), decl(a).span)),
            50..=55 => {
                let span = decl(a).tab_bar.as_ref().unwrap().span();
                let mut pop = |key| Box::new(exprs.remove(&key).unwrap());
                let e = match op {
                    50 => Expr::Ident(slot.into(), span),
                    51 => Expr::Call(atom(34), vec![*pop(b)], span),
                    52 => Expr::Member(pop(b), atom(36), span),
                    53 => Expr::Str(names[b as usize].into(), span),
                    54 => Expr::Binary(BinOp::Eq, pop(b), pop(c), span),
                    55 => Expr::Binary(BinOp::Or, pop(b), pop(c), span),
                    _ => unreachable!(),
                };
                exprs.insert((2 + ordinal * 6).try_into().unwrap(), e);
            }
            35 => {
                let base = if b == u32::MAX {
                    Expr::Str(atom(40 + c), s)
                } else {
                    remove[i] = Some((b - t.rows[i * 12 + 6]) as usize / 4);
                    t.original[b as usize / 4].value.clone()
                };
                let value = Expr::Ternary(
                    Box::new(exprs[&a].clone()),
                    Box::new(Expr::Str(atom(42), s)),
                    Box::new(base),
                    s,
                );
                changes[i].push(attr(&atom(35), value, s));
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
                    7 => decl(b).tab_bar.as_ref().unwrap().span(),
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
