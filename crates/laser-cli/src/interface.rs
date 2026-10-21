//! Seven facets are presentation until the checker proves their completeness.
//! @ref LLP 0001.019#4-reusable-interfaces-seven-facets-hashed-with-authority-on-function-types — never use this hash as a cache key
use crate::{
    commands::Compilation,
    obligations,
    output::{Output, record},
    query_support as q,
};
use laser_core::{Json, sha256::Sha256};
use laser_syntax::ast::*;

pub(crate) fn execute(kind: &str, subject: &str, out: &mut Output<'_>) -> Result<i32, String> {
    let c = q::load_subject(subject)?;
    let (name, item) = q::select(&c, subject)?;
    if kind == "expand" {
        return expand(&c, &name, item, out);
    }
    let mut r = record("query", &c.inputs.revision);
    r.set("query", kind);
    r.set("name", name);
    r.set(
        "id",
        q::identity(item).map(Json::from).unwrap_or(Json::Null),
    );
    r.set("state", q::state(&c, item));
    r.set("facets", facets(&c, item));
    r.set("summary_hash", summary_hash(&c, item));
    r.set("summary_status", "partial");
    r.set("hash_use", "presentation");
    r.set(
        "diagnostics",
        Json::Array(
            c.parse_diags
                .items
                .iter()
                .chain(&c.check_diags.items)
                .filter(|d| q::contains(item.span, d.span))
                .map(|d| d.to_json(&c.inputs.sources, &c.inputs.revision))
                .collect(),
        ),
    );
    out.emit(r);
    Ok(i32::from(c.errors() != 0))
}
fn expand(c: &Compilation, name: &str, item: &Item, out: &mut Output<'_>) -> Result<i32, String> {
    // LANE-STUB: Tables has no generated-item source renderings yet. Do not
    // manufacture source that has never been generated or checked by sema.
    let mut r = record("query", &c.inputs.revision);
    r.set("query", "expand");
    r.set("name", name);
    r.set("status", "unknown");
    r.set("items", Json::Array(vec![]));
    r.set(
        "reason",
        "checker generated-item source renderings are unavailable",
    );
    c.diagnostics(out);
    out.diagnostic(
        &laser_core::Diagnostic::error(
            "E_UNSUPPORTED",
            item.span,
            "query expand requires checker generated-item source renderings",
        ),
        &c.inputs.sources,
        &c.inputs.revision,
    );
    out.emit(r);
    Ok(1)
}

// LANE-STUB: replace the partial facet adapter with Tables.summaries (or the
// checker's summary function). Unknown facts stay explicit rather than being
// inferred from an empty row or silently advertised as absent.
pub(crate) fn facets(c: &Compilation, item: &Item) -> Json {
    let mut facets = Json::object();
    let mut types = Json::object();
    types.set("signature", declaration(item));
    if let Some((tables, id)) = c
        .tables
        .as_ref()
        .and_then(|t| q::definition(t, item).map(|id| (t, id)))
    {
        if let Some(form) = tables.def(id).form {
            types.set(
                "form",
                match form {
                    Form::Value => "value",
                    Form::Object => "object",
                    Form::Frozen => "frozen",
                },
            );
        }
    }
    facets.set("types_and_bounds", types);
    facets.set("effects", obligations::effects(c, item));
    let mut requirements = Json::object();
    requirements.set("creates_managed_storage", "unknown");
    requirements.set("restrictions", Json::Array(vec![]));
    requirements.set("foreign", Json::Array(vec![]));
    facets.set("requirements", requirements);
    let mut access = Json::object();
    let mut callbacks = Vec::new();
    let mut authority = Json::object();
    let mut bounds = Vec::new();
    let mut params = Vec::new();
    if let ItemKind::Fn(f) = &item.kind {
        if let Some(p) = &f.self_param {
            params.push(parameter("self", p.mode));
        }
        for p in &f.params {
            params.push(parameter(&p.name.name, p.mode));
            if c.tables
                .as_ref()
                .and_then(|t| t.ty(p.ty.id))
                .is_some_and(|ty| matches!(ty, laser_sema::Ty::Fn { .. }))
                || matches!(p.ty.kind, TypeKind::Fn { .. })
            {
                let mut callback = Json::object();
                callback.set("parameter", p.name.name.clone());
                callback.set(
                    "retention",
                    if p.mode == ParamMode::Own {
                        "retained"
                    } else {
                        "borrowed"
                    },
                );
                callbacks.push(callback);
            }
            type_bounds(&p.ty, &format!("parameter:{}", p.name.name), &mut bounds);
        }
        access.set(
            "result",
            match f.ret.as_ref().map(|t| &t.kind) {
                Some(TypeKind::At { name, .. }) => format!("@{}", name.name),
                Some(TypeKind::Region { region, .. }) => format!("@{}", region.name),
                _ => "owned".into(),
            },
        );
        authority.set(
            "uses",
            q::signature(c, item)
                .map(|sig| strings(sig.uses.iter().map(String::as_str)))
                .unwrap_or_else(|| strings(f.uses.iter().map(|i| i.name.as_str()))),
        );
        if let Some(ret) = &f.ret {
            type_bounds(ret, "result", &mut bounds);
        }
    } else {
        authority.set("uses", Json::Array(vec![]));
        declared_types(item, &mut |ty, path| type_bounds(ty, path, &mut bounds));
    }
    access.set("parameters", Json::Array(params));
    facets.set("ownership_and_access", access);
    facets.set("callback_retention", Json::Array(callbacks));
    let capabilities = q::signature(c, item)
        .zip(c.tables.as_ref())
        .map(|(sig, tables)| {
            sig.params
                .iter()
                .filter_map(|(id, mode, ty)| {
                    let laser_sema::Ty::Adt { def, .. } = ty else {
                        return None;
                    };
                    if !matches!(
                        tables.def(*def).name.as_str(),
                        "Caps" | "Clock" | "Net" | "Console" | "Fs" | "Env" | "Random"
                    ) {
                        return None;
                    }
                    let mut p = parameter(&tables.def(*id).name, *mode);
                    p.set("type", crate::query::type_name(ty, tables));
                    Some(p)
                })
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    authority.set("capability_parameters", Json::Array(capabilities));
    authority.set("function_type_bounds", Json::Array(bounds));
    authority.set("footprint", footprint(c, item));
    facets.set("authority", authority);
    let mut obligations = obligations::signature_obligations(c, item);
    if let Some(sig) = q::signature(c, item) {
        let must_use = match &sig.ret {
            laser_sema::Ty::Adt { def, .. } => c
                .tables
                .as_ref()
                .is_some_and(|t| matches!(t.def(*def).name.as_str(), "Result" | "Option")),
            _ => false,
        };
        obligations.set("result_must_use", must_use);
    }
    facets.set("obligations", without_locations(obligations));
    canonical(facets)
}
fn parameter(name: &str, mode: ParamMode) -> Json {
    let mut p = Json::object();
    p.set("name", name);
    p.set("mode", obligations::mode(mode));
    p
}
fn strings<'a>(values: impl Iterator<Item = &'a str>) -> Json {
    let mut values = values.collect::<Vec<_>>();
    values.sort();
    values.dedup();
    Json::Array(values.into_iter().map(Json::from).collect())
}
fn declaration(item: &Item) -> String {
    fn strip(item: &mut Item) {
        item.attrs.retain(|a| a.name.name != "id");
        item.docs.clear();
        match &mut item.kind {
            ItemKind::Fn(f) => f.body = FnBody::None,
            ItemKind::Trait(t) => {
                for member in &mut t.items {
                    if let TraitItem::Fn(i) | TraitItem::Type(i) = member {
                        strip(i);
                    }
                }
            }
            ItemKind::Resource(r) => {
                for i in &mut r.signatures {
                    strip(i);
                }
            }
            _ => (),
        }
    }
    let mut item = item.clone();
    strip(&mut item);
    let file = File {
        id: item.id,
        span: item.span,
        file: item.span.file,
        profile: None,
        items: vec![item],
    };
    laser_syntax::print_file(&file).trim().to_string()
}
fn declared_types(item: &Item, visit: &mut impl FnMut(&Type, &str)) {
    match &item.kind {
        ItemKind::Type(t) => match &t.def {
            TypeDef::Record(fields) => {
                for f in fields {
                    visit(&f.ty, &f.name.name);
                }
            }
            TypeDef::Alias(ty) => visit(ty, "alias"),
            _ => (),
        },
        ItemKind::Resource(r) => {
            for f in &r.fields {
                visit(&f.ty, &f.name.name);
            }
        }
        ItemKind::Enum(e) => {
            for v in &e.variants {
                match &v.payload {
                    VariantPayload::Tuple(ts) => {
                        for (i, t) in ts.iter().enumerate() {
                            visit(t, &format!("{}.{i}", v.name.name));
                        }
                    }
                    VariantPayload::Record(fs) => {
                        for f in fs {
                            visit(&f.ty, &format!("{}.{}", v.name.name, f.name.name));
                        }
                    }
                    _ => (),
                }
            }
        }
        _ => (),
    }
}
fn type_bounds(ty: &Type, path: &str, out: &mut Vec<Json>) {
    match &ty.kind {
        TypeKind::Fn {
            params, ret, uses, ..
        } => {
            let mut bound = Json::object();
            bound.set("position", path);
            bound.set(
                "uses",
                uses.as_ref()
                    .map(|uses| strings(uses.iter().map(|i| i.name.as_str())))
                    .unwrap_or_else(|| Json::from("unknown")),
            );
            out.push(bound);
            for (i, p) in params.iter().enumerate() {
                type_bounds(p, &format!("{path}.parameter:{i}"), out);
            }
            if let Some(ret) = ret {
                type_bounds(ret, &format!("{path}.result"), out);
            }
        }
        TypeKind::Path(p) => {
            for s in &p.segments {
                for (i, t) in s.args.iter().enumerate() {
                    type_bounds(t, &format!("{path}.argument:{i}"), out);
                }
            }
        }
        TypeKind::Tuple(ts) => {
            for (i, t) in ts.iter().enumerate() {
                type_bounds(t, &format!("{path}.{i}"), out);
            }
        }
        TypeKind::View { elem, .. }
        | TypeKind::Array { elem, .. }
        | TypeKind::At { inner: elem, .. }
        | TypeKind::Region { inner: elem, .. }
        | TypeKind::Newtype(elem)
        | TypeKind::Refined { inner: elem, .. } => type_bounds(elem, path, out),
    }
}
fn without_locations(value: Json) -> Json {
    match value {
        Json::Object(entries) => Json::Object(
            entries
                .into_iter()
                .filter(|(k, _)| !matches!(k.as_str(), "span" | "revision"))
                .map(|(k, v)| (k, without_locations(v)))
                .collect(),
        ),
        Json::Array(values) => Json::Array(values.into_iter().map(without_locations).collect()),
        other => other,
    }
}
fn canonical(value: Json) -> Json {
    match value {
        Json::Object(entries) => {
            let mut entries = entries
                .into_iter()
                .map(|(k, v)| (k, canonical(v)))
                .collect::<Vec<_>>();
            entries.sort_by(|a, b| a.0.cmp(&b.0));
            Json::Object(entries)
        }
        Json::Array(values) => Json::Array(values.into_iter().map(canonical).collect()),
        other => other,
    }
}
pub(crate) fn summary_hash(c: &Compilation, item: &Item) -> String {
    let mut hash = Sha256::new();
    hash.update(facets(c, item).to_string_compact().as_bytes());
    format!("sha256:{}", hash.finish_hex())
}
pub(crate) fn footprint(_c: &Compilation, _item: &Item) -> Json {
    // LANE-STUB: Tables.footprints is absent. This conservative value also
    // covers unbounded function types nested transitively inside public types.
    Json::from("unknown")
}
pub(crate) fn footprints(c: &Compilation) -> Vec<Json> {
    q::items(c)
        .into_iter()
        .filter(|(_, i)| i.is_pub)
        .map(|(name, item)| {
            let mut r = Json::object();
            r.set("name", name);
            r.set("footprint", footprint(c, item));
            r.set("origin", "unknown");
            r
        })
        .collect()
}
pub(crate) fn pure(_c: &Compilation, _item: &Item) -> bool {
    // LANE-STUB: Tables.purity is absent. False is conservative, and context
    // labels its origin unknown so it cannot be read as a proved impure result.
    false
}
