use crate::{
    commands::Compilation,
    nodes,
    output::{Output, record},
};
use laser_core::{Json, SourceMap, Span};
use laser_sema::{Tables, Ty, types::FloatKind};
use laser_syntax::ast::*;
use std::path::Path;

#[cfg(test)]
pub(crate) fn execute(kind: &str, subject: &str, out: &mut Output<'_>) -> Result<i32, String> {
    execute_budget(kind, subject, 4000, out)
}
pub(crate) fn execute_budget(
    kind: &str,
    subject: &str,
    budget: usize,
    out: &mut Output<'_>,
) -> Result<i32, String> {
    if kind == "divergences" {
        let mut r = record("query", &laser_core::revision_of(&[]));
        r.set("query", kind);
        r.set("items", Json::Array(crate::divergences::items()));
        r.set("version", 1i64);
        out.emit(r);
        return Ok(0);
    }
    if matches!(kind, "interface" | "expand") {
        return crate::interface::execute(kind, subject, out);
    }
    if kind == "context" {
        return crate::context::execute(subject, budget, out);
    }
    if matches!(kind, "storage" | "access") {
        return crate::obligations::execute(kind, subject, out);
    }

    let (path, position) = if kind == "type" {
        let (file_line, col) = subject
            .rsplit_once(':')
            .ok_or("type query requires file:line:col")?;
        let (file, line) = file_line
            .rsplit_once(':')
            .ok_or("type query requires file:line:col")?;
        let line = line.parse::<u32>().map_err(|_| "invalid line number")?;
        let col = col.parse::<u32>().map_err(|_| "invalid column number")?;
        if line == 0 || col == 0 {
            return Err("line and column are one-based".into());
        }
        (file, Some((line, col)))
    } else {
        (subject, None)
    };
    let c = if Path::new(path).extension().is_some_and(|ext| ext == "lsr") {
        crate::query_support::load_file_package(path)?
    } else {
        Compilation::load(&[path.to_owned()], true)?
    };
    c.diagnostics(out);
    let mut r = record("query", &c.inputs.revision);
    r.set("query", kind);
    match kind {
        "symbols" => {
            let mut items = Vec::new();
            for file in &c.files {
                symbols(&file.items, "", &c.inputs.sources, &mut items);
            }
            mark_states(&c, &mut items);
            r.set("items", Json::Array(items));
        }
        "effects" => {
            let mut items = effects(&c);
            mark_states(&c, &mut items);
            r.set("items", Json::Array(items));
        }
        "capabilities" => capabilities(&c, &mut r),
        "type" => {
            let (line, col) = position.unwrap();
            let canonical = Path::new(path)
                .canonicalize()
                .map_err(|e| format!("{path}: {e}"))?;
            let index = c
                .inputs
                .canonical_paths
                .iter()
                .position(|p| p == &canonical)
                .ok_or("query file is not in the package")?;
            let source = &c.inputs.sources.files()[index];
            if line as usize > source.line_count() {
                return Err("line is outside the file".into());
            }
            let text = source.line_text(line);
            if col as usize > text.chars().count() + 1 {
                return Err("column is outside the line".into());
            }
            let start = source
                .text
                .split_inclusive('\n')
                .take(line as usize - 1)
                .map(str::len)
                .sum::<usize>();
            let offset = start
                + text
                    .char_indices()
                    .nth(col as usize - 1)
                    .map(|(i, _)| i)
                    .unwrap_or(text.len());
            let node = nodes::locations(&c.files)
                .into_iter()
                .filter(|(id, s)| {
                    c.tables.as_ref().is_some_and(|t| t.types.contains_key(id))
                        && s.file == source.id
                        && s.start as usize <= offset
                        && offset < s.end as usize
                })
                .min_by_key(|(_, s)| s.len());
            let ty = node.and_then(|(id, _)| c.tables.as_ref()?.types.get(&id));
            let known = ty.is_some_and(|t| !matches!(t, Ty::Error | Ty::Infer(_)));
            let mut items = Vec::new();
            for file in &c.files {
                symbols(&file.items, "", &c.inputs.sources, &mut items);
            }
            mark_states(&c, &mut items);
            r.set("items", Json::Array(items));
            r.set("subject", subject);
            r.set(
                "type",
                ty.map(|t| Json::from(type_name(t, c.tables.as_ref().unwrap())))
                    .unwrap_or(Json::Null),
            );
            let (storage, sharing) = ty
                .filter(|_| known)
                .map(|t| type_forms(t, c.tables.as_ref().unwrap()))
                .unwrap_or((Json::Null, Json::Null));
            r.set("storage", storage);
            r.set("sharing", sharing);
            r.set("status", if known { "known" } else { "unknown" });
            r.set("origin", if known { "checked" } else { "unknown" });
            if !known {
                r.set("reason", "no checked type is available for this source node; see compilation diagnostics");
            }
            if let Some((_, span)) = node {
                r.set("span", laser_core::diag::span_json(&c.inputs.sources, span));
            }
        }
        _ => unreachable!(),
    }
    out.emit(r);
    Ok(i32::from(c.errors() != 0))
}

pub(crate) fn symbols(items: &[Item], prefix: &str, sm: &SourceMap, out: &mut Vec<Json>) {
    for item in items {
        let (name, kind, _end) = match &item.kind {
            ItemKind::Fn(f) => (
                f.name.name.as_str(),
                "fn",
                match &f.body {
                    FnBody::Block(b) => b.span.start,
                    FnBody::Todo(s) => s.start,
                    FnBody::None => item.span.end,
                },
            ),
            ItemKind::Type(t) => (t.name.name.as_str(), "type", item.span.end),
            ItemKind::Enum(e) => (e.name.name.as_str(), "enum", item.span.end),
            ItemKind::Trait(t) => (t.name.name.as_str(), "trait", item.span.end),
            ItemKind::Resource(r) => (r.name.name.as_str(), "resource", item.span.end),
            ItemKind::Const(c) => (c.name.name.as_str(), "const", c.value.span.start),
            ItemKind::Test(t) => (
                t.name.as_str(),
                if t.is_property { "property" } else { "test" },
                t.body.span.start,
            ),
            ItemKind::Impl(i) => {
                let namespace = sm.get(item.span.file).slice(i.for_type.span);
                for member in &i.items {
                    if let ImplItem::Fn(f) = member {
                        symbols(
                            std::slice::from_ref(f),
                            &format!("{prefix}{namespace}."),
                            sm,
                            out,
                        );
                    }
                }
                continue;
            }
            ItemKind::Import(_) => continue,
        };
        let mut r = Json::object();
        r.set("name", format!("{prefix}{name}"));
        r.set("kind", kind);
        r.set("span", laser_core::diag::span_json(sm, item.span));
        r.set("pub", item.is_pub);
        r.set("signature", signature(item));
        if item.attr("trap_free").is_some() {
            let mut claim = Json::object();
            claim.set("trap_free", "asserted");
            r.set("claims", claim);
        }
        out.push(r);
        match &item.kind {
            ItemKind::Resource(r) => symbols(&r.signatures, &format!("{prefix}{name}."), sm, out),
            ItemKind::Trait(t) => {
                for member in &t.items {
                    if let TraitItem::Fn(f) = member {
                        symbols(
                            std::slice::from_ref(f),
                            &format!("{prefix}{name}."),
                            sm,
                            out,
                        );
                    }
                }
            }
            _ => {}
        }
    }
}

pub(crate) fn signature(item: &Item) -> String {
    let mut item = item.clone();
    item.docs.clear();
    item.attrs.clear();
    if let ItemKind::Fn(function) = &mut item.kind {
        if !matches!(function.body, FnBody::Todo(_)) {
            function.body = FnBody::None;
        }
    }
    let file = File {
        id: item.id,
        span: item.span,
        file: item.span.file,
        profile: None,
        items: vec![item],
    };
    laser_syntax::print_file(&file).trim().to_string()
}

pub(crate) fn mark_states(c: &Compilation, items: &mut Vec<Json>) {
    for item in items.iter_mut() {
        let span = item.get("span").cloned().unwrap_or(Json::Null);
        let overlaps = |s: Span| {
            let loc = laser_core::diag::span_json(&c.inputs.sources, s);
            loc.get("file") == span.get("file")
                && match (
                    loc.get("start").and_then(Json::as_array),
                    span.get("start").and_then(Json::as_array),
                    span.get("end").and_then(Json::as_array),
                ) {
                    (Some(p), Some(a), Some(b)) => {
                        let key = |x: &[Json]| (x[0].as_i64().unwrap(), x[1].as_i64().unwrap());
                        key(p) >= key(a) && key(p) < key(b)
                    }
                    _ => false,
                }
        };
        let invalid = c
            .parse_diags
            .items
            .iter()
            .chain(&c.check_diags.items)
            .any(|d| d.severity == laser_core::Severity::Error && overlaps(d.span));
        let state = c.tables.as_ref().and_then(|t| {
            t.defs
                .iter()
                .enumerate()
                .find(|(_, d)| {
                    d.span.is_some_and(overlaps)
                        && matches!(
                            d.kind,
                            laser_sema::DefKind::Fn
                                | laser_sema::DefKind::Test
                                | laser_sema::DefKind::Const
                        )
                })
                .and_then(|(i, d)| {
                    t.item_states
                        .get(&laser_sema::DefId(i as u32))
                        .copied()
                        .or(d.state)
                })
        });
        item.set(
            "state",
            if invalid || state == Some(laser_sema::ItemState::Invalid) {
                "invalid"
            } else if state == Some(laser_sema::ItemState::Incomplete)
                || item
                    .get("signature")
                    .and_then(Json::as_str)
                    .is_some_and(|s| s.ends_with(" todo"))
            {
                "incomplete"
            } else {
                "complete"
            },
        );
    }
    // Parser recovery may discard the malformed declaration entirely.
    for d in c
        .parse_diags
        .items
        .iter()
        .filter(|d| d.severity == laser_core::Severity::Error)
    {
        let mut item = Json::object();
        item.set("name", "<invalid>");
        item.set("state", "invalid");
        item.set("signature", Json::Null);
        item.set(
            "span",
            laser_core::diag::span_json(&c.inputs.sources, d.span),
        );
        item.set("code", d.code);
        items.push(item);
    }
}

fn capabilities(c: &Compilation, out: &mut Json) {
    let mut items = effects(c);
    mark_states(c, &mut items);
    out.set("items", Json::Array(items));
    let Some(tables) = &c.tables else {
        out.set("bounds", "unknown");
        out.set("footprints", "unknown");
        return;
    };
    let capability = |ty: &Ty| match ty {
        Ty::Adt { def, .. } => matches!(
            tables.def(*def).name.as_str(),
            "Caps" | "Clock" | "Net" | "Console" | "Fs" | "Env" | "Args" | "Random"
        ),
        _ => false,
    };
    let mut origins = Vec::new();
    let mut main_parameters = Vec::new();
    for (index, def) in tables.defs.iter().enumerate() {
        let id = laser_sema::DefId(index as u32);
        if let Some(sig) = tables.fn_sigs.get(&id) {
            if def.span.is_none() {
                continue;
            }
            for name in &sig.uses {
                let mut origin = Json::object();
                origin.set("kind", "uses");
                origin.set("function", def.name.clone());
                origin.set("capability", name.clone());
                origin.set(
                    "origin",
                    if sig.uses_declared {
                        "declared"
                    } else {
                        "inferred"
                    },
                );
                origin.set("bounds", "unknown");
                origin.set(
                    "span",
                    laser_core::diag::span_json(&c.inputs.sources, def.span.unwrap()),
                );
                origins.push(origin);
            }
            if tables.main == Some(id) {
                for (param, _, ty) in &sig.params {
                    if capability(ty) {
                        let mut p = Json::object();
                        p.set("name", tables.def(*param).name.clone());
                        p.set("type", type_name(ty, tables));
                        p.set("bounds", "unknown");
                        main_parameters.push(p);
                    }
                }
            }
        }
        if def.kind == laser_sema::DefKind::Provided {
            let mut origin = Json::object();
            origin.set("kind", "provide");
            origin.set("name", def.name.clone());
            origin.set("origin", "checked");
            origin.set(
                "type",
                tables
                    .def_types
                    .get(&id)
                    .map(|t| type_name(t, tables))
                    .unwrap_or("unknown".into()),
            );
            origin.set("bounds", "unknown");
            if let Some(span) = def.span {
                origin.set("span", laser_core::diag::span_json(&c.inputs.sources, span));
            }
            origins.push(origin);
        }
    }
    let locations = nodes::locations(&c.files)
        .into_iter()
        .collect::<std::collections::BTreeMap<_, _>>();
    let mut closures = tables.closures.iter().collect::<Vec<_>>();
    closures.sort_by_key(|(id, _)| id.0);
    let mut transfers = Vec::new();
    for (node, closure) in closures {
        for (def, mode) in &closure.captures {
            if let Some(ty) = tables.def_types.get(def).filter(|t| capability(t)) {
                let mut transfer = Json::object();
                transfer.set("name", tables.def(*def).name.clone());
                transfer.set("type", type_name(ty, tables));
                transfer.set("mode", format!("{mode:?}").to_lowercase());
                transfer.set("escaping", closure.escaping);
                transfer.set("origin", "checked");
                transfer.set("bounds", "unknown");
                if let Some(span) = locations.get(node) {
                    transfer.set(
                        "span",
                        laser_core::diag::span_json(&c.inputs.sources, *span),
                    );
                }
                transfers.push(transfer);
            }
        }
    }
    out.set("origins", Json::Array(origins));
    out.set("main_parameters", Json::Array(main_parameters));
    out.set("transfers", Json::Array(transfers));
    out.set("bounds", "unknown");
    out.set("aggregate_capture_authority", "unknown");
    out.set("footprints", Json::Array(crate::interface::footprints(c)));
}

pub(crate) fn effects(c: &Compilation) -> Vec<Json> {
    let mut symbols_found = Vec::new();
    for f in &c.files {
        symbols(&f.items, "", &c.inputs.sources, &mut symbols_found);
    }
    let tables = c.tables.as_ref();
    mark_states(c, &mut symbols_found);
    symbols_found
        .into_iter()
        .filter(|s| s.get("kind").and_then(Json::as_str) == Some("fn"))
        .map(|s| {
            let name = s.get("name").and_then(Json::as_str).unwrap();
            let signature = tables.and_then(|t| {
                t.fn_sigs
                    .iter()
                    .find(|(id, _)| {
                        let d = t.def(**id);
                        d.name == name.rsplit('.').next().unwrap()
                            && d.span.is_some_and(|span| {
                                let symbol_span = s.get("span").unwrap();
                                let start =
                                    symbol_span.get("start").and_then(Json::as_array).unwrap();
                                let end = symbol_span.get("end").and_then(Json::as_array).unwrap();
                                let pos = c.inputs.sources.pos(span.file, span.start);
                                symbol_span.get("file").and_then(Json::as_str)
                                    == Some(c.inputs.sources.path(span.file))
                                    && (pos.line as i64, pos.col as i64)
                                        >= (start[0].as_i64().unwrap(), start[1].as_i64().unwrap())
                                    && (pos.line as i64, pos.col as i64)
                                        < (end[0].as_i64().unwrap(), end[1].as_i64().unwrap())
                            })
                    })
                    .map(|(_, sig)| sig)
            });
            let mut r = Json::object();
            r.set("name", name);
            r.set("span", s.get("span").unwrap().clone());
            if let Some(sig) = signature.filter(|sig| {
                sig.effects_declared || s.get("state").and_then(Json::as_str) == Some("complete")
            }) {
                r.set(
                    "effects",
                    Json::Array(
                        sig.effects
                            .effects
                            .iter()
                            .map(|e| Json::from(e.name()))
                            .collect(),
                    ),
                );
                r.set(
                    "effect_variables",
                    Json::Array(
                        sig.effects
                            .vars
                            .iter()
                            .map(|id| Json::from(tables.unwrap().def(*id).name.clone()))
                            .collect(),
                    ),
                );
                r.set(
                    "uses",
                    Json::Array(sig.uses.iter().cloned().map(Json::from).collect()),
                );
                r.set(
                    "origin",
                    if sig.effects_declared {
                        "declared"
                    } else {
                        "inferred"
                    },
                );
            } else {
                r.set("effects", Json::Null);
                r.set("origin", "unknown");
                r.set(
                    "reason",
                    if s.get("signature")
                        .and_then(Json::as_str)
                        .is_some_and(|s| s.ends_with(" todo"))
                    {
                        "function body is a hole and its effects were not declared"
                    } else {
                        "function effects are unavailable from a complete checked body"
                    },
                );
            }
            r
        })
        .collect()
}

// @ref LLP 0001.002#84-storage-policies — storage and sharing are independent query facts
pub(crate) fn type_forms(ty: &Ty, tables: &Tables) -> (Json, Json) {
    if let Ty::Region { inner, region } = ty {
        return (
            Json::from(format!("region:{}", tables.def(*region).name)),
            type_forms(inner, tables).1,
        );
    }
    if let Ty::View { .. } = ty {
        return ("view".into(), "view".into());
    }
    let sharing = match ty {
        Ty::Adt { def, .. } => tables.def(*def).form.unwrap_or(Form::Value),
        _ => Form::Value,
    };
    match sharing {
        Form::Object => ("managed".into(), "object".into()),
        Form::Frozen => ("managed".into(), "frozen".into()),
        Form::Value => ("owned".into(), "value".into()),
    }
}

pub(crate) fn type_name(t: &Ty, tables: &Tables) -> String {
    let list = |ts: &[Ty]| {
        ts.iter()
            .map(|t| type_name(t, tables))
            .collect::<Vec<_>>()
            .join(", ")
    };
    match t {
        Ty::Bool => "bool".into(),
        Ty::Int(i) => i.name().into(),
        Ty::Float(f) => match f {
            FloatKind::F32 => "f32",
            FloatKind::F64 => "f64",
        }
        .into(),
        Ty::Str => "string".into(),
        Ty::Bytes => "bytes".into(),
        Ty::Unit => "()".into(),
        Ty::Never => "Never".into(),
        Ty::Tuple(ts) => format!("({})", list(ts)),
        Ty::Array(n, t) => format!("[{n}]{}", type_name(t, tables)),
        Ty::View { mutable, elem } => format!(
            "[]{}{}",
            if *mutable { "mut " } else { "" },
            type_name(elem, tables)
        ),
        Ty::Fn {
            is_async,
            params,
            param_modes,
            ret,
            effects,
            uses,
        } => {
            let params = params
                .iter()
                .enumerate()
                .map(|(i, ty)| {
                    let mode = match param_modes.get(i).copied().unwrap_or(ParamMode::Default) {
                        ParamMode::Default => "",
                        ParamMode::Own => "own ",
                        ParamMode::Inout => "inout ",
                        ParamMode::Read => "read ",
                    };
                    format!("{mode}{}", type_name(ty, tables))
                })
                .collect::<Vec<_>>()
                .join(", ");
            let mut name = format!(
                "{}fn({params}) -> {} ! {{{}}}",
                if *is_async { "async " } else { "" },
                type_name(ret, tables),
                effects
                    .effects
                    .iter()
                    .map(|e| e.name())
                    .collect::<Vec<_>>()
                    .join(", ")
            );
            if let Some(uses) = uses {
                name.push_str(" uses ");
                name.push_str(&if uses.is_empty() {
                    "{}".into()
                } else {
                    uses.join(", ")
                });
            }
            name
        }
        Ty::Adt { def, args } => format!(
            "{}{}",
            tables.def(*def).name,
            if args.is_empty() {
                String::new()
            } else {
                format!("<{}>", list(args))
            }
        ),
        Ty::Param(d) => tables.def(*d).name.clone(),
        Ty::Region { inner, region } => {
            format!("{} @{}", type_name(inner, tables), tables.def(*region).name)
        }
        Ty::SelfTy => "Self".into(),
        Ty::Infer(_) | Ty::Error => "unknown".into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::input::Inputs;
    use laser_core::{NodeId, diag::Diagnostics};
    use laser_sema::{
        DefInfo, DefKind,
        tables::FnSig,
        types::{Effect, EffectSet, IntKind},
    };

    #[test]
    fn queries_preserve_declared_neighbors_and_use_checked_effects() {
        let text = "fn kept() -> i53 { 1 }\nfn bad() -> i53 { missing() }\n";
        let mut sm = SourceMap::new();
        let file = sm.add("query.lsr", text);
        let ident = |name: &str, start, end| Ident {
            id: NodeId(start),
            span: Span::new(file, start, end),
            name: name.into(),
        };
        let function = |name: &str, start, end, name_start| Item {
            id: NodeId(start),
            span: Span::new(file, start, end),
            docs: vec![],
            attrs: vec![],
            is_pub: false,
            kind: ItemKind::Fn(FnDecl {
                name: ident(name, name_start, name_start + name.len() as u32),
                is_async: false,
                generics: vec![],
                self_param: None,
                params: vec![],
                ret: None,
                effects: None,
                uses: vec![],
                requires: vec![],
                ensures: vec![],
                decreases: None,
                body: FnBody::Block(Block {
                    id: NodeId(end),
                    span: Span::new(file, end - 5, end),
                    stmts: vec![],
                }),
            }),
        };
        let kept = function("kept", 0, 22, 3);
        let bad = function("bad", 23, text.len() as u32, 26);
        let ast = File {
            id: NodeId(100),
            span: Span::new(file, 0, text.len() as u32),
            file,
            profile: None,
            items: vec![kept, bad],
        };
        let mut tables = Tables::default();
        // Name-only definition spans are valid too; effects lookup cannot require
        // sema to duplicate an entire item's syntax span.
        let def = tables.add_def(DefInfo {
            kind: DefKind::Fn,
            name: "kept".into(),
            span: Some(Span::new(file, 3, 7)),
            node: Some(NodeId(0)),
            parent: None,
            is_pub: false,
            form: None,
            builtin: None,
            param_mode: None,
            mutable: false,
            state: None,
        });
        let mut row = EffectSet::empty();
        row.insert(Effect::Trap);
        tables.fn_sigs.insert(
            def,
            FnSig {
                def,
                is_async: false,
                generics: vec![],
                self_mode: None,
                params: vec![],
                ret: Ty::Int(IntKind::I53),
                effects: row,
                effects_declared: false,
                uses: vec![],
                uses_declared: false,
            },
        );
        let c = Compilation {
            inputs: Inputs {
                sources: sm,
                in_memory: true,
                paths: vec!["query.lsr".into()],
                canonical_paths: vec!["query.lsr".into()],
                revision: "test".into(),
            },
            module_paths: vec![(file, "query.lsr".into())],
            files: vec![ast],
            tables: Some(tables),
            parse_diags: Diagnostics::new(),
            check_diags: Diagnostics::new(),
        };
        let mut found = Vec::new();
        symbols(&c.files[0].items, "", &c.inputs.sources, &mut found);
        assert_eq!(found.len(), 2);
        assert_eq!(found[0].get("name").and_then(Json::as_str), Some("kept"));
        let found = effects(&c);
        assert_eq!(
            found[0].get("effects").and_then(Json::as_array).unwrap(),
            &[Json::from("trap")]
        );
        assert_eq!(
            found[0].get("origin").and_then(Json::as_str),
            Some("inferred")
        );
        assert_eq!(found[1].get("effects"), Some(&Json::Null));
        assert_eq!(
            found[1].get("origin").and_then(Json::as_str),
            Some("unknown")
        );
    }

    #[test]
    fn semantic_type_rendering_keeps_views_and_unknowns_explicit() {
        let tables = Tables::default();
        assert_eq!(
            type_name(
                &Ty::View {
                    mutable: true,
                    elem: Box::new(Ty::Int(IntKind::I53))
                },
                &tables
            ),
            "[]mut i53"
        );
        assert_eq!(
            type_name(&Ty::Tuple(vec![Ty::Str, Ty::Bool]), &tables),
            "(string, bool)"
        );
        assert_eq!(type_name(&Ty::Error, &tables), "unknown");
    }
}

#[cfg(test)]
mod recovery_tests {
    use super::*;
    use std::collections::BTreeMap;

    #[test]
    fn signatures_use_the_printer_and_invalid_neighbors_keep_declared_interfaces() {
        let c = Compilation::from_inputs(crate::session_compile::inputs(BTreeMap::from([("query.lsr".into(),
            "// leading ordinary comment\n/// documentation\npub fn kept( x : i53 ) -> i53 ! {} { x }\nfn bad() -> i53 { unknown() }\n".into())])), true).unwrap();
        assert_eq!(c.errors(), 1);
        let mut found = Vec::new();
        symbols(&c.files[0].items, "", &c.inputs.sources, &mut found);
        mark_states(&c, &mut found);
        assert_eq!(
            found[0].get("signature").and_then(Json::as_str),
            Some("pub fn kept(x: i53) -> i53 ! {}")
        );
        assert_eq!(
            found[0].get("state").and_then(Json::as_str),
            Some("complete")
        );
        assert_eq!(
            found[1].get("state").and_then(Json::as_str),
            Some("invalid")
        );
        let mut found = effects(&c);
        mark_states(&c, &mut found);
        assert_eq!(found[0].get("effects"), Some(&Json::Array(vec![])));
        assert_eq!(
            found[1].get("state").and_then(Json::as_str),
            Some("invalid")
        );
    }

    #[test]
    fn capabilities_include_origins_main_and_checked_captures_in_source_order() {
        let text = r#"
fn count() -> size ! {io} uses net { net.pending() }
pub fn main(caps: Caps) ! {alloc, io} {
  provide caps.net as net { count() }
  let console = caps.console
  let callback = || console.print("message")
  let args = caps.args
  let args_callback = || args.list()
}
fn invalid() -> i53 { missing }
"#;
        let c = Compilation::from_inputs(
            crate::session_compile::inputs(BTreeMap::from([("query.lsr".into(), text.into())])),
            true,
        )
        .unwrap();
        assert_eq!(c.errors(), 1, "{:?}", c.check_diags.items);
        let mut result = Json::object();
        capabilities(&c, &mut result);
        let origins = result.get("origins").unwrap().as_array().unwrap();
        assert!(
            origins
                .iter()
                .any(|o| o.get("kind").and_then(Json::as_str) == Some("provide"))
        );
        assert!(
            origins
                .iter()
                .any(|o| o.get("kind").and_then(Json::as_str) == Some("uses"))
        );
        assert_eq!(
            result.get("main_parameters").unwrap().as_array().unwrap()[0]
                .get("type")
                .and_then(Json::as_str),
            Some("Caps")
        );
        assert_eq!(
            result.get("transfers").unwrap().as_array().unwrap()[0]
                .get("type")
                .and_then(Json::as_str),
            Some("Console")
        );
        assert!(
            result
                .get("transfers")
                .unwrap()
                .as_array()
                .unwrap()
                .iter()
                .any(|t| t.get("type").and_then(Json::as_str) == Some("Args"))
        );
        assert_eq!(result.get("bounds").and_then(Json::as_str), Some("unknown"));
        let mut again = Json::object();
        capabilities(&c, &mut again);
        assert_eq!(result, again);
    }

    #[test]
    fn malformed_declaration_is_reported_alongside_a_valid_neighbor() {
        let c = Compilation::from_inputs(
            crate::session_compile::inputs(BTreeMap::from([(
                "query.lsr".into(),
                "fn broken( { }\nfn kept() -> i53 { 42 }\n".into(),
            )])),
            true,
        )
        .unwrap();
        assert!(c.errors() > 0);
        let mut found = Vec::new();
        symbols(&c.files[0].items, "", &c.inputs.sources, &mut found);
        mark_states(&c, &mut found);
        assert!(found.iter().any(
            |item| item.get("name").and_then(Json::as_str) == Some("kept")
                && item.get("state").and_then(Json::as_str) == Some("complete")
        ));
        assert!(
            found
                .iter()
                .any(|item| item.get("state").and_then(Json::as_str) == Some("invalid"))
        );
    }
}

#[cfg(test)]
#[test]
fn type_query_answers_a_valid_neighbor_in_an_invalid_file() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(format!(
        "../../target/lane5-query-{}.lsr",
        std::process::id()
    ));
    std::fs::write(
        &path,
        "fn kept(x: i53) -> i53 { x }\nfn bad() -> i53 { missing }\n",
    )
    .unwrap();
    let mut bytes = Vec::new();
    let result = execute(
        "type",
        &format!("{}:1:26", path.display()),
        &mut Output::new(&mut bytes, false),
    );
    std::fs::remove_file(path).unwrap();
    assert_eq!(result.unwrap(), 1);
    let output = String::from_utf8(bytes).unwrap();
    let record = output
        .lines()
        .map(|s| Json::parse(s).unwrap())
        .find(|j| j.get("kind").and_then(Json::as_str) == Some("query"))
        .unwrap();
    assert_eq!(
        record.get("type").and_then(Json::as_str),
        Some("i53"),
        "{output}"
    );
    assert!(
        record
            .get("items")
            .unwrap()
            .as_array()
            .unwrap()
            .iter()
            .any(|j| j.get("name").and_then(Json::as_str) == Some("bad")
                && j.get("state").and_then(Json::as_str) == Some("invalid"))
    );
}

#[cfg(test)]
#[test]
fn review2_queries_keep_holes_invalid_items_and_unknown_effect_rows() {
    let c = Compilation::from_inputs(crate::session_compile::inputs(std::collections::BTreeMap::from([
        ("query.lsr".into(), "fn hole() -> i53 todo\nfn caller() -> i53 { hole() }\nfn declared() -> i53 ! {io} todo\nfn broken() -> i53 { missing }\nfn good() -> i53 { 42 }".into())
    ])), true).unwrap();
    let mut found = Vec::new();
    symbols(&c.files[0].items, "", &c.inputs.sources, &mut found);
    mark_states(&c, &mut found);
    let states = found
        .iter()
        .map(|s| s.get("state").and_then(Json::as_str).unwrap())
        .collect::<Vec<_>>();
    assert_eq!(
        states,
        [
            "incomplete",
            "incomplete",
            "incomplete",
            "invalid",
            "complete"
        ]
    );
    assert_eq!(
        found[0].get("signature").and_then(Json::as_str),
        Some("fn hole() -> i53 todo")
    );
    let found = effects(&c);
    assert_eq!(found[0].get("effects"), Some(&Json::Null));
    assert_eq!(
        found[0].get("origin").and_then(Json::as_str),
        Some("unknown")
    );
    assert!(
        found[0]
            .get("reason")
            .and_then(Json::as_str)
            .unwrap()
            .contains("hole")
    );
    assert_eq!(found[1].get("effects"), Some(&Json::Null));
    assert_eq!(
        found[2].get("effects"),
        Some(&Json::Array(vec!["io".into()]))
    );
    assert_eq!(
        found[2].get("origin").and_then(Json::as_str),
        Some("declared")
    );
    assert_eq!(found[3].get("effects"), Some(&Json::Null));
    assert_eq!(found[4].get("effects"), Some(&Json::Array(vec![])));
}
