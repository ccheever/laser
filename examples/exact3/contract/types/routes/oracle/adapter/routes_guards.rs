use crate::{
    infer,
    rt::{ask, k},
    Scope, Sink, Ty, TypeError, Types,
};
use contract_syntax::{Expr, File, Node};
use std::collections::BTreeSet;
#[path = "guard_input.rs"]
mod input;

pub(crate) fn check_route_guards(file: &File, scope: &Scope, types: &Types, sink: &mut Sink) {
    links(file, scope, types, sink);
    let (Some(routes), Some(_)) = (&file.routes, file.components.first()) else {
        return;
    };
    let (names, roots) = input::roots(file);
    let (flags, resources) = input::resources(file);
    for row in &routes.rows {
        let Some(g) = &row.guard else { continue };
        let mut ids = BTreeSet::new();
        contract_syntax::inline::routes::collect_expr_idents(
            &g.condition,
            &mut BTreeSet::new(),
            &mut ids,
        );
        let send = |p: &[u32], name: &str, pool: &str, sink: &mut Sink| {
            let (code, message) = ask(k::ct_routes_guard, p, &row.name, name, pool, "");
            let id = match code {
                0 | 4 => return code,
                1 => "type-route-guard-scope",
                2 => "type-route-guard-bool",
                3 => "route-guard-resource-shape",
                _ => unreachable!(),
            };
            sink.errors.push(TypeError {
                id,
                message,
                span: g.span,
            });
            code
        };
        let start = sink.errors.len();
        for id in ids {
            send(&names, &id, &roots, sink);
        }
        if send(&[1, (sink.errors.len() - start) as u32, 0], "", "", sink) == 4 {
            match infer(&g.condition, scope, &types.shapes) {
                Ok(t) => {
                    send(
                        &[1, 0, if t == Ty::Bool { 1 } else { 2 }],
                        &format!("{t:?}"),
                        "",
                        sink,
                    );
                }
                Err(e) => sink.errors.push(e),
            }
        }
        for name in contract_syntax::inline::routes::guard_root_resources(file, &g.condition) {
            send(&flags, &name, &resources, sink);
        }
    }
}
fn links(file: &File, scope: &Scope, types: &Types, sink: &mut Sink) {
    let table = types.shapes.routes.as_ref();
    for c in &file.components {
        for node in Node::walk(&c.view) {
            let Node::Element { tag, attrs, .. } = node else {
                continue;
            };
            let (mut p, pool) = input::attrs(attrs, file.routes.is_some(), table.is_some());
            let (win, message) = ask(k::ct_routes_link, &p, tag, &pool, "", "");
            if win != 0 {
                sink.errors.push(TypeError {
                    id: "type-link-window",
                    message,
                    span: attrs[win as usize - 1].span,
                });
            }
            p[0] = 1;
            let (href, _) = ask(k::ct_routes_link, &p, tag, &pool, "", "");
            if href == 0 {
                continue;
            }
            let value = &attrs[(href / 4) as usize].value;
            match (href % 4, value) {
                (1, Expr::Str(url, span)) => {
                    if ask(k::ct_routes_link, &[2, 0], url, "", "", "").0 != 2 {
                        continue;
                    }
                    let redirects = file.routes.as_ref().map(|r| exact_route::Table {
                        routes: r
                            .redirects
                            .iter()
                            .enumerate()
                            .map(|(i, x)| exact_route::Route {
                                name: format!("_redirect_{i}"),
                                pattern: x.from_pattern.clone(),
                                parent: None,
                                tab: false,
                                notfound: false,
                                allowed_values: None,
                            })
                            .collect(),
                    });
                    let hit = super::route_matches(table.unwrap(), url)
                        || redirects
                            .as_ref()
                            .is_some_and(|r| super::route_matches(r, url));
                    let (code, message) = ask(
                        k::ct_routes_link,
                        &[2, if hit { 1 } else { 2 }],
                        url,
                        "",
                        "",
                        "",
                    );
                    if code != 0 {
                        sink.errors.push(TypeError {
                            id: "type-link-href",
                            message,
                            span: *span,
                        })
                    }
                }
                (2, Expr::Template(parts, _)) => {
                    let (p, text) = input::parts(parts);
                    if ask(k::ct_routes_link, &p, &text, "", "", "").0 == 1 {
                        if let Err(e) = super::check_route_location(value, scope, &types.shapes) {
                            sink.errors.push(e)
                        }
                    }
                }
                _ => unreachable!(),
            }
        }
    }
}
