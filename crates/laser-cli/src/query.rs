use crate::{
    commands::Compilation,
    nodes,
    output::{Output, record},
};
use laser_core::{Json, SourceMap, Span};
use laser_sema::{Tables, Ty, types::FloatKind};
use laser_syntax::ast::*;
use std::path::Path;

pub(crate) fn execute(kind: &str, subject: &str, out: &mut Output<'_>) -> Result<i32, String> {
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
    let package = if position.is_some() {
        Path::new(path)
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or(Path::new("."))
    } else {
        Path::new(path)
    };
    let c = Compilation::load(&[package.to_string_lossy().into_owned()], kind != "symbols")?;
    c.diagnostics(out);
    let mut r = record("query", &c.inputs.revision);
    r.set("query", kind);
    match kind {
        "symbols" => {
            let mut items = Vec::new();
            for file in &c.files {
                symbols(&file.items, "", &c.inputs.sources, &mut items);
            }
            r.set("items", Json::Array(items));
        }
        "effects" => r.set("items", Json::Array(effects(&c))),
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
            r.set("subject", subject);
            r.set(
                "type",
                ty.map(|t| Json::from(type_name(t, c.tables.as_ref().unwrap())))
                    .unwrap_or(Json::Null),
            );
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

fn symbols(items: &[Item], prefix: &str, sm: &SourceMap, out: &mut Vec<Json>) {
    for item in items {
        let (name, kind, end) = match &item.kind {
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
            ItemKind::Test(t) => (t.name.as_str(), "test", t.body.span.start),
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
        r.set(
            "signature",
            sm.get(item.span.file)
                .slice(Span::new(item.span.file, item.span.start, end))
                .trim(),
        );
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

fn effects(c: &Compilation) -> Vec<Json> {
    let mut symbols_found = Vec::new();
    for f in &c.files {
        symbols(&f.items, "", &c.inputs.sources, &mut symbols_found);
    }
    let tables = c.tables.as_ref();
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
            if let Some(sig) = signature {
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
                    "function signature is unavailable from semantic analysis",
                );
            }
            r
        })
        .collect()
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
            ret,
            effects,
        } => format!(
            "{}fn({}) -> {} ! {{{}}}",
            if *is_async { "async " } else { "" },
            list(params),
            type_name(ret, tables),
            effects
                .effects
                .iter()
                .map(|e| e.name())
                .collect::<Vec<_>>()
                .join(", ")
        ),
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
                paths: vec!["query.lsr".into()],
                canonical_paths: vec!["query.lsr".into()],
                revision: "test".into(),
            },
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
