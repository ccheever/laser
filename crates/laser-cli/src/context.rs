//! A revision-bound implementation task, assembled without executing any tests.
use crate::{
    commands::Compilation,
    obligations,
    output::{Output, record},
    query, query_support as q,
};
use laser_core::Json;
use laser_sema::{DefId, Tables, Ty};
use laser_syntax::ast::*;
use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path as FsPath,
};

pub(crate) fn execute(subject: &str, budget: usize, out: &mut Output<'_>) -> Result<i32, String> {
    let (path, name) = q::split_subject(subject);
    let c = if name.is_some() {
        q::load_file_package(path)?
    } else {
        // An identity is package-local. Find its source before loading its package,
        // so unrelated examples and negative fixtures cannot invalidate the task.
        let paths = q::source_paths(FsPath::new("."), false)?;
        let mut found = Vec::new();
        for path in paths {
            let inputs = crate::input::Inputs::read(std::slice::from_ref(&path))?;
            let parsed = Compilation::from_inputs(inputs, false)?;
            if q::items(&parsed)
                .iter()
                .any(|(_, item)| identity(item).as_deref() == Some(subject))
            {
                found.push(path);
            }
        }
        if found.len() != 1 {
            return Err(format!(
                "item identity `{subject}` matched {} files; use file:name for an item without an id",
                found.len()
            ));
        }
        q::load_file_package(&found[0])?
    };
    let canonical = if name.is_some() {
        Some(std::fs::canonicalize(path).map_err(|e| e.to_string())?)
    } else {
        None
    };
    let mut candidates = q::items(&c)
        .into_iter()
        .filter(|(n, item)| {
            if let Some(name) = name {
                n == name
                    && canonical
                        .as_ref()
                        .is_some_and(|p| &c.inputs.canonical_paths[item.span.file.0 as usize] == p)
            } else {
                identity(item).as_deref() == Some(subject)
            }
        })
        .collect::<Vec<_>>();
    if candidates.len() > 1 {
        let bodies = candidates.iter().filter(|(_, item)| matches!(&item.kind, ItemKind::Fn(f) if !matches!(f.body, FnBody::None))).cloned().collect::<Vec<_>>();
        let definitions = candidates
            .iter()
            .filter_map(|(_, item)| c.tables.as_ref().and_then(|t| q::definition(t, item)))
            .collect::<BTreeSet<_>>();
        if bodies.len() == 1 && definitions.len() == 1 {
            candidates = bodies;
        }
    }
    if candidates.len() != 1 {
        return Err(format!(
            "item `{subject}` matched {} declarations",
            candidates.len()
        ));
    }
    let (name, item) = &candidates[0];
    // All current diagnostics on the item live inside the budgeted task; no
    // unbudgeted diagnostic stream can duplicate or destabilize the response.
    out.emit(build(&c, name, item, budget));
    Ok(i32::from(c.errors() != 0))
}
fn identity(item: &Item) -> Option<String> {
    item.attr("id")
        .and_then(|a| a.args.first())
        .and_then(|a| match a {
            AttrArg::Str(_, s) => Some(s.clone()),
            AttrArg::Ident(i) => Some(i.name.clone()),
            _ => None,
        })
}
fn type_dependencies(ty: &Ty, defs: &mut BTreeSet<DefId>) {
    match ty {
        Ty::Adt { def, args } => {
            defs.insert(*def);
            for t in args {
                type_dependencies(t, defs);
            }
        }
        Ty::Param(def) => {
            defs.insert(*def);
        }
        Ty::Tuple(ts) => {
            for t in ts {
                type_dependencies(t, defs);
            }
        }
        Ty::Array(_, t) | Ty::View { elem: t, .. } | Ty::Region { inner: t, .. } => {
            type_dependencies(t, defs)
        }
        Ty::Fn { params, ret, .. } => {
            for t in params {
                type_dependencies(t, defs);
            }
            type_dependencies(ret, defs);
        }
        _ => (),
    }
}
fn generic_parameters(t: &Tables, defs: &[DefId]) -> String {
    if defs.is_empty() {
        return String::new();
    }
    format!(
        "<{}>",
        defs.iter()
            .map(|id| {
                let name = &t.def(*id).name;
                match t.bounds.get(id).filter(|bounds| !bounds.is_empty()) {
                    Some(bounds) => format!("{name}: {}", bounds.join(" + ")),
                    None => name.clone(),
                }
            })
            .collect::<Vec<_>>()
            .join(", ")
    )
}
fn interface(t: &Tables, id: DefId) -> Json {
    let info = t.def(id);
    let mut r = Json::object();
    let receiver = t
        .method_receivers
        .get(&id)
        .map(|ty| query::type_name(ty, t));
    let name = receiver
        .as_ref()
        .map(|receiver| format!("{receiver}.{}", info.name))
        .unwrap_or_else(|| info.name.clone());
    r.set("name", name);
    if let Some(sig) = t.fn_sigs.get(&id) {
        let mut params = Vec::new();
        if let Some(mode) = sig.self_mode {
            params.push(format!(
                "{}self",
                match mode {
                    ParamMode::Own => "own ",
                    ParamMode::Inout => "inout ",
                    _ => "",
                }
            ));
        }
        params.extend(sig.params.iter().map(|(id, mode, ty)| {
            format!(
                "{}{}: {}",
                match mode {
                    ParamMode::Own => "own ",
                    ParamMode::Inout => "inout ",
                    _ => "",
                },
                t.def(*id).name,
                query::type_name(ty, t)
            )
        }));
        let mut row = sig
            .effects
            .effects
            .iter()
            .map(|e| e.name())
            .collect::<Vec<_>>();
        row.sort();
        let variables = sig
            .effects
            .vars
            .iter()
            .map(|id| format!(" + {}", t.def(*id).name))
            .collect::<String>();
        r.set(
            "signature",
            format!(
                "{}fn {}{}({}) -> {} ! {{{}}}{}{}",
                if sig.is_async { "async " } else { "" },
                info.name,
                generic_parameters(t, &sig.generics),
                params.join(", "),
                query::type_name(&sig.ret, t),
                row.join(", "),
                variables,
                if sig.uses.is_empty() {
                    String::new()
                } else {
                    format!(" uses {}", sig.uses.join(", "))
                }
            ),
        );
        r.set(
            "origin",
            if sig.effects_declared {
                "declared"
            } else {
                "inferred"
            },
        );
        if let Some(mode) = sig.self_mode {
            r.set("self_mode", obligations::mode(mode));
        }
    } else {
        let generics = t
            .generics
            .get(&id)
            .map(|ids| generic_parameters(t, ids))
            .unwrap_or_default();
        let prefix = match info.kind {
            laser_sema::DefKind::Resource => "resource",
            laser_sema::DefKind::Enum => "enum",
            laser_sema::DefKind::Trait => "trait",
            laser_sema::DefKind::Generic => "type parameter",
            _ => match info.form {
                Some(Form::Object) => "object type",
                Some(Form::Frozen) => "frozen type",
                _ => "value type",
            },
        };
        r.set("signature", format!("{prefix} {}{generics}", info.name));
        r.set("origin", "declared");
    }
    r
}
fn interfaces(c: &Compilation, item: &Item) -> Vec<Json> {
    let Some(t) = &c.tables else {
        return vec![];
    };
    let mut defs = BTreeSet::new();
    if let Some(sig) = q::signature(c, item) {
        for (_, _, ty) in &sig.params {
            type_dependencies(ty, &mut defs);
        }
        type_dependencies(&sig.ret, &mut defs);
    }
    // Includes names in generic bounds and refined predicates, whose syntax
    // can impose an interface beyond the types of ordinary parameters.
    for (node, span) in crate::nodes::locations(&c.files)
        .into_iter()
        .filter(|(_, s)| q::contains(item.span, *s))
    {
        if let Some(laser_sema::Res::Def(id)) = t.res(node) {
            if matches!(
                t.def(id).kind,
                laser_sema::DefKind::Fn
                    | laser_sema::DefKind::Record
                    | laser_sema::DefKind::Enum
                    | laser_sema::DefKind::Resource
                    | laser_sema::DefKind::Trait
                    | laser_sema::DefKind::Newtype
                    | laser_sema::DefKind::Refinement
            ) {
                defs.insert(id);
            }
        }
        let _ = span;
    }
    q::body(
        item,
        &mut |e| {
            defs.extend(q::callees(t, e));
        },
        &mut |_| {},
    );
    if let Some(id) = q::definition(t, item) {
        defs.remove(&id);
    }
    let declarations = q::items(c);
    let by_def = declarations
        .iter()
        .filter_map(|(name, item)| q::definition(t, item).map(|id| (id, (name, *item))))
        .collect::<BTreeMap<_, _>>();
    let mut results = Vec::new();
    for id in defs {
        let mut r = interface(t, id);
        if let Some((name, item)) = by_def.get(&id) {
            r.set("name", name.as_str());
            r.set("source_signature", query::signature(item));
            if !t.fn_sigs.contains_key(&id) {
                r.set("signature", query::signature(item));
            }
            r.set(
                "span",
                laser_core::diag::span_json(&c.inputs.sources, item.span),
            );
            r.set("state", q::state(c, item));
        } else if !t.fn_sigs.contains_key(&id) {
            if let Some(fields) = t.fields.get(&id) {
                r.set(
                    "signature",
                    format!(
                        "{} type {} = {{{}}}",
                        match t.def(id).form {
                            Some(Form::Object) => "object",
                            Some(Form::Frozen) => "frozen",
                            _ => "value",
                        },
                        t.def(id).name,
                        fields
                            .iter()
                            .map(|(name, ty)| format!("{name}: {}", query::type_name(ty, t)))
                            .collect::<Vec<_>>()
                            .join(", ")
                    ),
                );
            } else if let Some(variants) = t.variants.get(&id) {
                r.set(
                    "signature",
                    format!(
                        "enum {} {{{}}}",
                        t.def(id).name,
                        variants
                            .iter()
                            .map(|(id, ts)| format!(
                                "{}({})",
                                t.def(*id).name,
                                ts.iter()
                                    .map(|ty| query::type_name(ty, t))
                                    .collect::<Vec<_>>()
                                    .join(", ")
                            ))
                            .collect::<Vec<_>>()
                            .join(", ")
                    ),
                );
            }
        }
        results.push(r);
    }
    results.sort_by_key(Json::to_string_compact);
    results.dedup();
    results
}
fn examples(c: &Compilation, item: &Item) -> Vec<Json> {
    let Some(sig) = q::signature(c, item) else {
        return vec![];
    };
    let t = c.tables.as_ref().unwrap();
    let parameters = sig
        .params
        .iter()
        .map(|(_, _, ty)| query::type_name(ty, t))
        .collect::<BTreeSet<_>>();
    let effects = &sig.effects.effects;
    let mut examples = Vec::new();
    for (name, other) in q::items(c) {
        if other.id == item.id || q::state(c, other) != "complete" {
            continue;
        }
        let ItemKind::Fn(f) = &other.kind else {
            continue;
        };
        let FnBody::Block(_) = &f.body else {
            continue;
        };
        let Some(other_sig) = q::signature(c, other) else {
            continue;
        };
        let other_params = other_sig
            .params
            .iter()
            .map(|(_, _, ty)| query::type_name(ty, t))
            .collect::<BTreeSet<_>>();
        let shared_parameters = parameters.intersection(&other_params).count();
        let shared_effects = effects
            .iter()
            .filter(|e| other_sig.effects.contains(**e))
            .count();
        let mut r = q::base(c, &name, other);
        r.set("signature", query::signature(other));
        let mut canonical = other.clone();
        canonical.attrs.clear();
        canonical.docs.clear();
        let source = File {
            id: canonical.id,
            span: canonical.span,
            file: canonical.span.file,
            profile: None,
            items: vec![canonical],
        };
        r.set("body", laser_syntax::print_file(&source).trim());
        r.set("shared_parameter_types", shared_parameters);
        r.set("shared_effects", shared_effects);
        let matching_return_type = sig.ret == other_sig.ret;
        r.set("matching_return_type", matching_return_type);
        examples.push((
            shared_parameters + usize::from(matching_return_type),
            shared_effects,
            name,
            other.span,
            r,
        ));
    }
    examples.sort_by(|a, b| {
        b.0.cmp(&a.0)
            .then_with(|| b.1.cmp(&a.1))
            .then_with(|| a.2.cmp(&b.2))
            .then_with(|| (a.3.file, a.3.start).cmp(&(b.3.file, b.3.start)))
    });
    examples.into_iter().map(|(_, _, _, _, r)| r).collect()
}
fn tests(c: &Compilation, item: &Item) -> Vec<Json> {
    let Some(t) = &c.tables else {
        return vec![];
    };
    let Some(id) = q::definition(t, item) else {
        return vec![];
    };
    let mut tests = Vec::new();
    for (name, other) in q::items(c)
        .into_iter()
        .filter(|(_, i)| matches!(i.kind, ItemKind::Test(_)))
    {
        let mut calls = false;
        q::body(
            other,
            &mut |e| {
                calls |= q::callees(t, e).contains(&id);
            },
            &mut |_| {},
        );
        if calls {
            let mut r = q::base(c, &name, other);
            r.set(
                "evidence",
                if q::state(c, other) == "invalid" {
                    "unknown"
                } else {
                    "not_run"
                },
            );
            r.set("relationship", "static call");
            tests.push(r);
        }
    }
    tests.sort_by_key(Json::to_string_compact);
    tests
}
// @ref LLP 0001.003#23-queries — context is stable and reports every budget omission
pub(crate) fn build(c: &Compilation, name: &str, item: &Item, budget: usize) -> Json {
    let mut r = record("query", &c.inputs.revision);
    r.set("query", "context");
    r.set(
        "id",
        identity(item)
            .unwrap_or_else(|| format!("{}:{name}", c.inputs.sources.path(item.span.file))),
    );
    r.set("name", name);
    r.set("signature", query::signature(item));
    r.set("state", q::state(c, item));
    r.set(
        "span",
        laser_core::diag::span_json(&c.inputs.sources, item.span),
    );
    r.set("budget_tokens", budget);
    let mut diagnostics = c
        .parse_diags
        .items
        .iter()
        .chain(&c.check_diags.items)
        .filter(|d| q::contains(item.span, d.span))
        .map(|d| d.to_json(&c.inputs.sources, &c.inputs.revision))
        .collect::<Vec<_>>();
    diagnostics.sort_by_key(Json::to_string_compact);
    let sections = [
        (
            "obligations",
            vec![obligations::signature_obligations(c, item)],
        ),
        ("effects", vec![obligations::effects(c, item)]),
        ("diagnostics", diagnostics),
        ("tests", tests(c, item)),
        ("interfaces", interfaces(c, item)),
        ("examples", examples(c, item)),
    ];
    let mut omitted = BTreeSet::new();
    for (key, values) in &sections {
        for i in 0..values.len() {
            omitted.insert(format!("{key}[{i}]"));
        }
        r.set(
            *key,
            if matches!(*key, "obligations" | "effects") {
                Json::Null
            } else {
                Json::Array(vec![])
            },
        );
    }
    set_omitted(&mut r, &omitted);
    for (key, values) in sections {
        let scalar = matches!(key, "obligations" | "effects");
        let mut chosen = Vec::new();
        for (i, value) in values.into_iter().enumerate() {
            let label = format!("{key}[{i}]");
            omitted.remove(&label);
            let mut candidate = r.clone();
            if scalar {
                candidate.set(key, value.clone());
            } else {
                let mut entries = chosen.clone();
                entries.push(value.clone());
                candidate.set(key, Json::Array(entries));
            }
            set_omitted(&mut candidate, &omitted);
            if (candidate.to_string_compact().len() + 1).div_ceil(4) <= budget {
                r = candidate;
                chosen.push(value);
            } else {
                omitted.insert(label);
            }
        }
    }
    set_omitted(&mut r, &omitted);
    let minimum = (r.to_string_compact().len() + 1).div_ceil(4);
    if minimum > budget {
        r.set("minimum_required_tokens", minimum);
        loop {
            let actual = (r.to_string_compact().len() + 1).div_ceil(4);
            if r.get("minimum_required_tokens").and_then(Json::as_i64) == Some(actual as i64) {
                break;
            }
            r.set("minimum_required_tokens", actual);
        }
    }
    r
}
fn set_omitted(r: &mut Json, omitted: &BTreeSet<String>) {
    r.set(
        "omitted",
        Json::Array(omitted.iter().cloned().map(Json::from).collect()),
    );
}
