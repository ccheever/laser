//! Static ownership and storage facts, kept separate from runtime census measurements.
use crate::{
    commands::Compilation,
    output::{Output, record},
    query, query_support as q,
};
use laser_core::{Json, Span};
use laser_sema::{DefId, DefKind, Tables, Ty, types::Effect};
use laser_syntax::ast::*;
use std::collections::BTreeSet;

pub(crate) fn execute(kind: &str, subject: &str, out: &mut Output<'_>) -> Result<i32, String> {
    let (path, selected) = q::split_subject(subject);
    let c = if path.ends_with(".lsr") {
        q::load_file_package(path)?
    } else {
        Compilation::load(&[path.into()], true)?
    };
    let file = if path.ends_with(".lsr") {
        let canonical = std::fs::canonicalize(path).map_err(|e| e.to_string())?;
        Some(
            c.inputs
                .canonical_paths
                .iter()
                .position(|p| p == &canonical)
                .ok_or("query file is outside its package")?,
        )
    } else {
        None
    };
    c.diagnostics(out);
    let mut items = Vec::new();
    let declarations = q::items(&c);
    for (name, item) in &declarations {
        if !matches!(item.kind, ItemKind::Fn(_))
            || selected.is_some_and(|s| s != name.as_str())
            || file.is_some_and(|f| f != item.span.file.0 as usize)
        {
            continue;
        }
        if matches!(&item.kind, ItemKind::Fn(f) if matches!(f.body, FnBody::None)) {
            let definition = c.tables.as_ref().and_then(|t| q::definition(t, item));
            if definition.is_some()
                && declarations.iter().any(|(_, other)| {
                    matches!(&other.kind, ItemKind::Fn(f) if !matches!(f.body, FnBody::None))
                        && c.tables.as_ref().and_then(|t| q::definition(t, other)) == definition
                })
            {
                continue;
            }
        }
        let mut r = q::base(&c, &name, item);
        r.set(
            "facts",
            if kind == "storage" {
                storage(&c, item)
            } else {
                access(&c, item)
            },
        );
        items.push(r);
    }
    if selected.is_some() && items.is_empty() {
        return Err(format!("no function matches `{subject}`"));
    }
    let mut r = record("query", &c.inputs.revision);
    r.set("query", kind);
    r.set("items", Json::Array(items));
    out.emit(r);
    Ok(i32::from(c.errors() != 0))
}
fn site(c: &Compilation, span: Span, kind: &str) -> Json {
    let mut r = Json::object();
    r.set("kind", kind);
    r.set("span", laser_core::diag::span_json(&c.inputs.sources, span));
    r
}
fn sorted(mut entries: Vec<Json>) -> Json {
    entries.sort_by_key(Json::to_string_compact);
    entries.dedup();
    Json::Array(entries)
}
pub(crate) fn effects(c: &Compilation, item: &Item) -> Json {
    let mut r = Json::object();
    if let Some(sig) =
        q::signature(c, item).filter(|s| s.effects_declared || q::state(c, item) == "complete")
    {
        r.set(
            "origin",
            if sig.effects_declared {
                "declared"
            } else {
                "inferred"
            },
        );
        r.set(
            "row",
            sorted(
                sig.effects
                    .effects
                    .iter()
                    .map(|e| Json::from(e.name()))
                    .collect(),
            ),
        );
        let t = c.tables.as_ref().unwrap();
        r.set(
            "variables",
            sorted(
                sig.effects
                    .vars
                    .iter()
                    .map(|id| Json::from(t.def(*id).name.clone()))
                    .collect(),
            ),
        );
        r.set(
            "uses",
            sorted(sig.uses.iter().cloned().map(Json::from).collect()),
        );
    } else {
        r.set("origin", "unknown");
        r.set("row", Json::Null);
        if let ItemKind::Fn(f) = &item.kind {
            r.set(
                "uses",
                sorted(f.uses.iter().map(|i| Json::from(i.name.clone())).collect()),
            );
        }
        r.set(
            "reason",
            "body is incomplete or invalid and no effect row was declared",
        );
    }
    r
}
// @ref LLP 0001.002#84-storage-policies — static allocation sites do not claim measured bytes
pub(crate) fn storage(c: &Compilation, item: &Item) -> Json {
    let mut allocations = Vec::new();
    let mut promotions = Vec::new();
    let mut boxes = Vec::new();
    let mut regions = Vec::new();
    q::body(
        item,
        &mut |e| {
            let mut kinds = Vec::new();
            match &e.kind {
                ExprKind::Record { .. } => kinds.push("record"),
                ExprKind::RecordUpdate { .. } => kinds.push("record_update"),
                ExprKind::List(_) => kinds.push("list"),
                _ => (),
            }
            if let Some(t) = &c.tables {
                for id in q::callees(t, e) {
                    let d = t.def(id);
                    if let Some(sig) = t
                        .fn_sigs
                        .get(&id)
                        .filter(|s| s.effects.contains(Effect::Alloc))
                    {
                        let mut r = site(c, e.span, "call");
                        r.set("callee", d.name.clone());
                        r.set(
                            "origin",
                            if sig.effects_declared {
                                "declared"
                            } else {
                                "inferred"
                            },
                        );
                        allocations.push(r);
                    }
                    if d.name == "clone"
                        || d.builtin.as_deref().is_some_and(|b| b.ends_with(".clone"))
                    {
                        kinds.push("clone");
                    }
                    if d.name == "promote" || d.builtin.as_deref() == Some("promote") {
                        promotions.push(site(c, e.span, "promote"));
                    }
                }
                if let ExprKind::Call { callee, .. } = &e.kind {
                    if q::callees(t, e).is_empty() {
                        if let Some(Ty::Fn { effects, .. }) = t.types.get(&callee.id) {
                            if effects.contains(Effect::Alloc) {
                                let mut r = site(c, e.span, "call");
                                r.set("callee", "<indirect>");
                                r.set("origin", "declared");
                                allocations.push(r);
                            }
                        }
                    }
                }
                if let Some(ty) = t.types.get(&e.id) {
                    let (storage, sharing) = query::type_forms(ty, t);
                    if matches!(
                        e.kind,
                        ExprKind::Record { .. } | ExprKind::RecordUpdate { .. }
                    ) && sharing.as_str() == Some("object")
                    {
                        let mut r = site(c, e.span, "object");
                        r.set("type", query::type_name(ty, t));
                        r.set("storage", storage);
                        boxes.push(r);
                    }
                }
            }
            for kind in kinds {
                let mut r = site(c, e.span, kind);
                r.set("origin", "checked");
                if let Some((t, ty)) = c
                    .tables
                    .as_ref()
                    .and_then(|t| t.types.get(&e.id).map(|ty| (t, ty)))
                {
                    r.set("type", query::type_name(ty, t));
                    let (storage, sharing) = query::type_forms(ty, t);
                    r.set("storage", storage);
                    r.set("sharing", sharing.clone());
                    if let ExprKind::RecordUpdate { base, fields } = &e.kind {
                        // @ref LLP 0007#second-iteration--folding-in-the-2026-10-21-amendments — P16 borrows the base, clones unlisted fields, and gives objects a fresh identity.
                        r.set("base_access", "view");
                        r.set("new_object_identity", sharing.as_str() == Some("object"));
                        let plain = match ty {
                            Ty::Region { inner, .. } => inner.as_ref(),
                            ty => ty,
                        };
                        if let Ty::Adt { def, args } = plain {
                            let vars = t
                                .generics
                                .get(def)
                                .into_iter()
                                .flatten()
                                .copied()
                                .zip(args.iter().cloned())
                                .collect();
                            let cloned = t
                                .fields
                                .get(def)
                                .into_iter()
                                .flatten()
                                .filter(|(name, _)| !fields.iter().any(|f| f.name.name == *name))
                                .map(|(name, ty)| {
                                    let ty = q::substitute(ty, &vars);
                                    let mut field = Json::object();
                                    field.set("name", name.clone());
                                    field.set("type", query::type_name(&ty, t));
                                    field.set(
                                        "operation",
                                        if laser_sema::is_copyable(t, &ty) {
                                            "copy"
                                        } else {
                                            "clone"
                                        },
                                    );
                                    field
                                })
                                .collect();
                            r.set("cloned_fields", Json::Array(cloned));
                        }
                        r.set(
                            "base_span",
                            laser_core::diag::span_json(&c.inputs.sources, base.span),
                        );
                    }
                } else {
                    r.set("origin", "unknown");
                }
                allocations.push(r);
            }
        },
        &mut |s| {
            if let StmtKind::Region { name, .. } = &s.kind {
                let mut r = site(c, s.span, "region");
                r.set("name", name.name.clone());
                regions.push(r);
            }
        },
    );
    let mut r = Json::object();
    r.set("effects", effects(c, item));
    r.set("allocations", sorted(allocations));
    r.set("regions", sorted(regions));
    r.set("promotions", sorted(promotions));
    r.set("managed_boxes", sorted(boxes));
    r.set("measured_bytes", Json::Null);
    r.set(
        "body",
        if matches!(&item.kind, ItemKind::Fn(f) if matches!(f.body, FnBody::Todo(_))) {
            "unknown"
        } else {
            "available"
        },
    );
    r
}
pub(crate) fn mode(mode: ParamMode) -> &'static str {
    match mode {
        ParamMode::Default => "default",
        ParamMode::Inout => "inout",
        ParamMode::Own => "own",
        ParamMode::Read => "read",
    }
}
fn named_type(ty: &Ty, t: &Tables, name: &str) -> bool {
    match ty {
        Ty::Adt { def, args } => {
            t.def(*def).name == name || args.iter().any(|ty| named_type(ty, t, name))
        }
        Ty::Tuple(ts) => ts.iter().any(|ty| named_type(ty, t, name)),
        Ty::Region { inner, .. } => named_type(inner, t, name),
        _ => false,
    }
}
fn owns_resource(ty: &Ty, t: &Tables, seen: &mut BTreeSet<DefId>) -> bool {
    match ty {
        Ty::Adt { def, args } => {
            let d = t.def(*def);
            if d.kind == DefKind::Resource {
                return true;
            }
            if d.name == "Handle" || !seen.insert(*def) {
                return false;
            }
            let vars = t
                .generics
                .get(def)
                .into_iter()
                .flatten()
                .copied()
                .zip(args.iter().cloned())
                .collect();
            // @ref LLP 0007#second-iteration--folding-in-the-2026-10-21-amendments — P17 carries the inner obligation through a newtype.
            let result = if let Some(inner) = t.newtype_inners.get(def) {
                owns_resource(&q::substitute(inner, &vars), t, seen)
            } else if matches!(d.form, Some(Form::Object | Form::Frozen)) {
                false
            } else {
                args.iter().any(|ty| owns_resource(ty, t, seen))
                    || t.fields
                        .get(def)
                        .into_iter()
                        .flatten()
                        .any(|(_, ty)| owns_resource(&q::substitute(ty, &vars), t, seen))
                    || t.variants.get(def).into_iter().flatten().any(|(_, ts)| {
                        ts.iter()
                            .any(|ty| owns_resource(&q::substitute(ty, &vars), t, seen))
                    })
            };
            seen.remove(def);
            result
        }
        Ty::Tuple(ts) => ts.iter().any(|ty| owns_resource(ty, t, seen)),
        Ty::Array(_, ty) | Ty::Region { inner: ty, .. } => owns_resource(ty, t, seen),
        _ => false,
    }
}
fn parameter(c: &Compilation, t: &Tables, id: DefId, mode_: ParamMode, ty: &Ty) -> Json {
    let d = t.def(id);
    let mut r = d
        .span
        .map(|s| site(c, s, "parameter"))
        .unwrap_or_else(Json::object);
    r.set("name", d.name.clone());
    r.set("type", query::type_name(ty, t));
    r.set("mode", mode(mode_));
    if matches!(ty, Ty::Error | Ty::Infer(_)) {
        r.set("access", "unknown");
        r.set("resource_obligation", "unknown");
        r.set("storage", Json::Null);
        r.set("sharing", Json::Null);
        r.set("origin", "unknown");
        return r;
    }
    r.set(
        "access",
        match mode_ {
            ParamMode::Inout => "reservation",
            ParamMode::Own => "owned",
            _ if matches!(ty, Ty::View { .. }) || !laser_sema::is_copyable(t, ty) => "view",
            _ => "copy",
        },
    );
    if matches!(ty, Ty::Fn { .. }) {
        r.set(
            "callback",
            if mode_ == ParamMode::Own {
                "own"
            } else {
                "borrowed"
            },
        );
    }
    r.set(
        "resource_obligation",
        if owns_resource(ty, t, &mut BTreeSet::new()) {
            if mode_ == ParamMode::Own {
                "close or transfer before scope exit"
            } else {
                "caller retains close obligation"
            }
        } else {
            "none"
        },
    );
    if named_type(ty, t, "OpError") || named_type(ty, t, "Unresolved") {
        r.set(
            "unresolved_obligation",
            "resolve, transfer, or explicitly accept",
        );
        r.set(
            "accountable_owner",
            if mode_ == ParamMode::Own {
                "callee"
            } else {
                "caller"
            },
        );
    }
    let (storage, sharing) = query::type_forms(ty, t);
    r.set("storage", storage);
    r.set("sharing", sharing);
    r
}
pub(crate) fn signature_obligations(c: &Compilation, item: &Item) -> Json {
    let mut r = Json::object();
    if let (Some(t), Some(sig)) = (&c.tables, q::signature(c, item)) {
        let mut parameters = sig
            .params
            .iter()
            .map(|(id, mode, ty)| parameter(c, t, *id, *mode, ty))
            .collect::<Vec<_>>();
        if let ItemKind::Fn(f) = &item.kind {
            if let Some(self_param) = &f.self_param {
                if let Some(laser_sema::Res::SelfValue(id)) = t.res(self_param.id) {
                    if let Some(ty) = t.def_types.get(&id) {
                        parameters.push(parameter(c, t, id, self_param.mode, ty));
                    }
                }
            }
        }
        r.set("parameters", sorted(parameters));
        if let Some(mode_) = sig.self_mode {
            r.set("self_mode", mode(mode_));
            if let Some(id) = q::definition(t, item) {
                if let Some(ty) = t.method_receivers.get(&id) {
                    r.set("self_type", query::type_name(ty, t));
                    if owns_resource(ty, t, &mut BTreeSet::new()) {
                        r.set(
                            "self_resource_obligation",
                            if mode_ == ParamMode::Own {
                                "close or transfer before scope exit"
                            } else {
                                "caller retains close obligation"
                            },
                        );
                    }
                }
            }
        }
        r.set("result_type", query::type_name(&sig.ret, t));
        r.set(
            "result_resource",
            owns_resource(&sig.ret, t, &mut BTreeSet::new()),
        );
        r.set("result_owner", "caller");
        if named_type(&sig.ret, t, "OpError") || named_type(&sig.ret, t, "Unresolved") {
            r.set(
                "result_obligation",
                "resolve, transfer, or explicitly accept",
            );
        }
    } else {
        r.set("parameters", Json::Null);
        r.set("origin", "unknown");
    }
    r
}
// @ref LLP 0001.002#88-resources — unresolved outcomes retain an accountable owner
pub(crate) fn access(c: &Compilation, item: &Item) -> Json {
    let mut r = signature_obligations(c, item);
    let Some(t) = &c.tables else {
        return r;
    };
    let mut closures = Vec::new();
    let mut loans = Vec::new();
    let mut operations = Vec::new();
    let mut bindings = Vec::new();
    q::body(item, &mut |_| {}, &mut |s| match &s.kind {
        StmtKind::Let { pat, init, .. } => bindings.push((
            init.span,
            c.inputs
                .sources
                .get(pat.span.file)
                .slice(pat.span)
                .to_string(),
        )),
        StmtKind::Using { name, init } => bindings.push((init.span, name.name.clone())),
        _ => (),
    });
    q::body(
        item,
        &mut |e| {
            if let Some(closure) = t.closures.get(&e.id) {
                let mut r = site(c, e.span, "closure");
                r.set("escaping", closure.escaping);
                r.set(
                    "captures",
                    sorted(
                        closure
                            .captures
                            .iter()
                            .map(|(id, mode)| {
                                let mut capture = Json::object();
                                capture.set("name", t.def(*id).name.clone());
                                capture.set("mode", format!("{mode:?}").to_lowercase());
                                capture.set(
                                    "type",
                                    t.def_types
                                        .get(id)
                                        .map(|ty| Json::from(query::type_name(ty, t)))
                                        .unwrap_or(Json::Null),
                                );
                                capture
                            })
                            .collect(),
                    ),
                );
                closures.push(r);
            }
            if let Some(ty) = t
                .types
                .get(&e.id)
                .filter(|ty| named_type(ty, t, "OpError") || named_type(ty, t, "Unresolved"))
            {
                if matches!(
                    e.kind,
                    ExprKind::Call { .. } | ExprKind::MethodCall { .. } | ExprKind::Await(_)
                ) {
                    let mut r = site(c, e.span, "operation_obligation");
                    r.set("type", query::type_name(ty, t));
                    let owner = bindings
                        .iter()
                        .filter(|(s, _)| q::contains(*s, e.span))
                        .min_by_key(|(s, _)| s.len())
                        .map(|(_, n)| n.as_str());
                    r.set(
                        "accountable_owner",
                        owner.unwrap_or_else(|| {
                            item.name().map(|n| n.name.as_str()).unwrap_or("<item>")
                        }),
                    );
                    r.set("obligation", "resolve, transfer, or explicitly accept");
                    r.set("status", "potential");
                    operations.push(r);
                }
            }
            let (receiver, args) = match &e.kind {
                ExprKind::Call { args, .. } => (None, args.as_slice()),
                ExprKind::MethodCall { receiver, args, .. } => {
                    (Some(receiver.as_ref()), args.as_slice())
                }
                _ => return,
            };
            for id in q::callees(t, e) {
                if let Some(sig) = t.fn_sigs.get(&id) {
                    if let (Some(receiver), Some(mode_)) = (receiver, sig.self_mode) {
                        loan(c, t, receiver, mode_, &t.def(id).name, &mut loans);
                    }
                    for (arg, (_, mode_, _)) in args.iter().zip(&sig.params) {
                        loan(c, t, arg, *mode_, &t.def(id).name, &mut loans);
                    }
                }
            }
        },
        &mut |_| {},
    );
    let resources = t
        .defs
        .iter()
        .enumerate()
        .filter(|(_, d)| {
            matches!(d.kind, DefKind::Local) && d.span.is_some_and(|s| q::contains(item.span, s))
        })
        .filter_map(|(i, d)| {
            let id = DefId(i as u32);
            let ty = t.def_types.get(&id)?;
            if !owns_resource(ty, t, &mut BTreeSet::new()) {
                return None;
            }
            let mut r = site(c, d.span.unwrap(), "local");
            r.set("name", d.name.clone());
            r.set("type", query::type_name(ty, t));
            let automatic = t.cleanups.values().any(|defs| defs.contains(&id));
            r.set(
                "close_obligation",
                if automatic {
                    "scope cleanup"
                } else {
                    "explicit close or transfer"
                },
            );
            r.set("accountable_owner", d.name.clone());
            Some(r)
        })
        .collect();
    r.set("loans", sorted(loans));
    r.set("closures", sorted(closures));
    r.set("resources", sorted(resources));
    r.set("operations", sorted(operations));
    r.set(
        "body",
        if matches!(&item.kind, ItemKind::Fn(f) if matches!(f.body, FnBody::Todo(_))) {
            "unknown"
        } else {
            "available"
        },
    );
    r
}
fn loan(
    c: &Compilation,
    t: &Tables,
    e: &Expr,
    mode_: ParamMode,
    callee: &str,
    loans: &mut Vec<Json>,
) {
    let Some(ty) = t.types.get(&e.id) else {
        return;
    };
    if mode_ == ParamMode::Own
        || mode_ == ParamMode::Default
            && !matches!(ty, Ty::View { .. })
            && laser_sema::is_copyable(t, ty)
    {
        return;
    }
    let mut r = site(
        c,
        e.span,
        if mode_ == ParamMode::Inout {
            "reservation"
        } else {
            "view"
        },
    );
    r.set("place", c.inputs.sources.get(e.span.file).slice(e.span));
    r.set("callee", callee);
    r.set("mode", mode(mode_));
    r.set("type", query::type_name(ty, t));
    loans.push(r);
}

#[cfg(test)]
mod resource_tests {
    use super::*;
    #[test]
    fn generic_newtype_substitution_and_cycles_are_bounded() {
        let c = Compilation::from_inputs(
            crate::session_compile::inputs(std::collections::BTreeMap::from([(
                "a.lsr".into(),
                "type W<T> = T as newtype".into(),
            )])),
            true,
        )
        .unwrap();
        let mut t = c.tables.unwrap();
        let def = t
            .defs
            .iter()
            .position(|d| d.name == "W")
            .map(|i| DefId(i as u32))
            .unwrap();
        let resolver = t
            .defs
            .iter()
            .position(|d| d.name == "Resolver")
            .map(|i| DefId(i as u32))
            .unwrap();
        assert!(owns_resource(
            &Ty::adt(def, vec![Ty::adt(resolver, vec![])]),
            &t,
            &mut BTreeSet::new()
        ));
        assert!(!owns_resource(
            &Ty::adt(def, vec![Ty::Unit]),
            &t,
            &mut BTreeSet::new()
        ));
        t.newtype_inners.insert(def, Ty::adt(def, vec![Ty::Unit]));
        assert!(!owns_resource(
            &Ty::adt(def, vec![Ty::Unit]),
            &t,
            &mut BTreeSet::new()
        ));
    }
}
