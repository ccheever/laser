// Walk the borrowed syntax in source order, opening matching Rust and
// K frames at binding sites. Each key, including the list key itself,
// is checked only after its enclosing lexical frame is available.
use super::bridge::Publication;
use super::scopes::Directory;
use contract_syntax::{Expr, Node};
use contract_types::{infer, Checked, Ref, Scope, Shapes, Ty};

fn operand(p: &mut Publication, e: &Expr, frame: u32, scope: &Scope, shapes: &Shapes) {
    let id = p.header[5];
    p.expression(id, frame, id, e, scope, shapes);
    for (child, binds) in e.scoped_operands() {
        // A lambda or pattern callback needs the checker's contextual
        // bindings. Leave those sites to the explicit expression callback.
        if binds.is_empty() {
            operand(p, child, frame, scope, shapes);
        }
    }
}

fn view(
    p: &mut Publication,
    d: &mut Directory,
    nodes: &[Node],
    frame: u32,
    scope: &Scope,
    shapes: &Shapes,
) {
    for node in nodes {
        let ty = |e: &Expr| infer(e, scope, shapes).unwrap_or(Ty::Unknown);
        if let Node::Each {
            var,
            index,
            list,
            key,
            body,
            ..
        } = node
        {
            operand(p, list, frame, scope, shapes);
            let mut local = scope.clone();
            local.push_each_of(var, index.as_deref(), ty(list));
            let names = std::iter::once(var)
                .chain(index.iter())
                .map(|name| {
                    let (r, t) = local.lookup(name).unwrap();
                    (name.clone(), r, t.clone())
                })
                .collect::<Vec<_>>();
            let child = d.child(p, frame, 1, &names);
            operand(p, key, child, &local, shapes);
            view(p, d, body, child, &local, shapes);
            continue;
        }
        for e in node.exprs() {
            operand(p, e, frame, scope, shapes);
        }
        for (arm, (children, binds)) in node.scoped_child_lists().enumerate() {
            if children.is_empty() {
                continue;
            }
            let mut local = scope.clone();
            let child = match node {
                Node::Let { name, value, .. } => {
                    let t = ty(value);
                    local.push_let(name, 0, t.clone());
                    d.child(p, frame, 0, &[(name.clone(), Ref::Local(0), t)])
                }
                Node::Match { subject, some, .. } if arm == 0 => {
                    local.push_some_of(&some.0, ty(subject));
                    let (r, t) = local.lookup(&some.0).unwrap();
                    d.child(p, frame, 1, &[(some.0.clone(), r, t.clone())])
                }
                Node::Match { .. } | Node::When { .. } | Node::MatchArms { .. } => {
                    local.push_none();
                    let region = d.child(p, frame, 1, &[]);
                    // analyze's pattern walker uses unknown for unresolved payloads.
                    let names = binds
                        .iter()
                        .filter(|n| *n != "_")
                        .enumerate()
                        .map(|(i, n)| {
                            (n.to_owned(), Ref::Local(i.try_into().unwrap()), Ty::Unknown)
                        })
                        .collect::<Vec<_>>();
                    if names.is_empty() {
                        region
                    } else {
                        let id = d.child(p, region, 0, &names);
                        local.push(names);
                        id
                    }
                }
                _ => frame,
            };
            view(p, d, children, child, &local, shapes);
        }
    }
}

pub fn project(
    p: &mut Publication,
    d: &mut Directory,
    checked: &Checked<'_>,
    frame: u32,
    scope: &Scope,
) {
    let root = &checked.expanded.root;
    let shapes = &checked.types.shapes;
    for b in root
        .states
        .iter()
        .chain(&root.derives)
        .chain(&root.provides)
    {
        operand(p, &b.expr, frame, scope, shapes);
    }
    view(p, d, &root.view, frame, scope, shapes);
    if let Some(routes) = &checked.file.routes {
        for row in &routes.rows {
            for field in &row.fields {
                if field.name == "pages" {
                    operand(p, &field.value, frame, scope, shapes);
                }
            }
        }
    }
}
