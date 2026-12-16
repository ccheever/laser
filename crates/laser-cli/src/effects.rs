//! Read-only effect explanations from the verifier's own exhaustive scan.
//! @ref LLP 0034.007#first-product — show one shortest path in source order.
use crate::{format_span_loc, jstr, verify_cmd::Graph};
use laser_ir::IrModule;
use laser_syntax::{Span, compact::SourceMap};
use laser_verify::contracts::{MemoryEffect, visit_fn_effects};
use std::collections::{BTreeSet, VecDeque};

pub(super) fn location(m: &IrModule, map: Option<&SourceMap>, span: Span) -> (String, Span) {
    if let Some(map) = map {
        if let Some(origin) = map.origin(span) {
            return (format_span_loc(Some(&map.source), origin.span), origin.span);
        }
        return (
            format!("generated Beam {}", format_span_loc(Some(&m.source), span)),
            span,
        );
    }
    (format_span_loc(Some(&m.source), span), span)
}

pub(super) fn display(name: &str) -> String {
    if let Some((len, rest)) = name.strip_prefix("__ko").and_then(|s| s.split_once('_')) {
        if let Some((owner, tail)) = len.parse().ok().and_then(|n| rest.split_at_checked(n)) {
            if let Some(method) = tail.strip_prefix("_call_") {
                return format!("{owner}.{method}");
            }
        }
    }
    name.to_owned()
}

// @ref LLP 0043.044.000#source-of-each-finding — a call boundary
// without a checked allocation bound truncates the list.
struct Site {
    module: String,
    function: String,
    loc: String,
    kind: &'static str,
    operation: String,
}

impl Site {
    fn json(&self) -> String {
        format!(
            r#"{{"module":{},"fn":{},"loc":{},"kind":{},"operation":{}}}"#,
            jstr(&self.module),
            jstr(&self.function),
            jstr(&self.loc),
            jstr(self.kind),
            jstr(&self.operation)
        )
    }
}

fn unique<T>(mut values: impl Iterator<Item = T>) -> Result<T, &'static str> {
    let first = values.next().ok_or("unresolved_import")?;
    if values.next().is_some() {
        return Err("ambiguous_import");
    }
    Ok(first)
}

fn provider<'a>(
    root: &IrModule,
    deps: &'a [IrModule],
    caller: &IrModule,
    name: &str,
    symbol: &mut String,
) -> Result<(&'a IrModule, usize), &'static str> {
    let import = unique(caller.imported_fns.iter().filter(|a| a.name == name))?;
    *symbol = format!("{}.{}", import.module, name);
    if root.name == import.module {
        return Err("ambiguous_import");
    }
    let dep = unique(deps.iter().filter(|d| d.name == import.module))?;
    let (k, f) = unique(
        dep.functions
            .iter()
            .enumerate()
            .filter(|(_, f)| f.name == name),
    )?;
    if !import.certify.no_alloc || !f.certify.no_alloc {
        return Err("unbounded_import");
    }
    Ok((dep, k))
}

pub(super) struct Trace {
    path: Vec<String>,
    module: String,
    loc: String,
    span: Span,
    parent: Option<usize>,
    declaration: Option<usize>,
    expansion: &'static str,
    cause: Option<&'static str>,
    may_release: bool,
    opaque: bool,
}

fn optional(n: Option<usize>) -> String {
    n.map_or_else(|| "null".to_owned(), |n| n.to_string())
}

impl Trace {
    fn description(&self) -> (&'static str, &'static str, &'static str) {
        match self.cause {
            Some("Arena.push" | "Arena.fill") => (
                "K_ALLOC_GROW",
                "an arena can request heap storage as it grows",
                "write into a caller-supplied slice after checking its capacity, or move growth to preparation",
            ),
            Some("ambiguous_import") => (
                "K_ALLOC_IMPORT",
                "the imported provider is ambiguous",
                "resolve the conflicting module or function names",
            ),
            Some("unresolved_import") => (
                "K_ALLOC_IMPORT",
                "the imported provider is unavailable in this graph",
                "include the provider and check its interface",
            ),
            Some("unbounded_import") => (
                "K_ALLOC_IMPORT",
                "the imported interface lacks a checked no_alloc bound",
                "check the provider and its exported contract",
            ),
            Some("unknown provider") => (
                "K_ALLOC_UNKNOWN",
                "the provider has no checked allocation bound",
                "use a provider with a checked contract",
            ),
            Some(_) => (
                "K_ALLOC_STORAGE",
                "this storage operation is charged to no_alloc",
                "pass prepared storage into the function",
            ),
            None => (
                "K_NO_ALLOC",
                "no allocation in the portable IR call graph",
                "",
            ),
        }
    }
    pub fn blocks_no_alloc(&self) -> bool {
        self.cause.is_some()
    }

    pub fn print(&self) {
        let (code, reason, repair) = self.description();
        println!(
            "  {code}  {}  ({} {})",
            self.path.join(" → "),
            self.module,
            self.loc
        );
        println!("  {reason}");
        if !repair.is_empty() {
            println!("  {repair}");
        }
        if let Some(line) = self.declaration {
            println!("  field declared on line {line}");
        }
    }
    pub fn json(&self) -> String {
        let (code, reason, repair) = self.description();
        let path = self
            .path
            .iter()
            .map(|s| jstr(s))
            .collect::<Vec<_>>()
            .join(",");
        format!(
            r#"{{"code":{},"path":[{}],"module":{},"loc":{},"span":[{},{}],"parent_line":{},"declaration_line":{},"expansion":{},"reason":{},"hint":{},"no_alloc":{},"may_release":{},"unknown_provider":{}}}"#,
            jstr(code),
            path,
            jstr(&self.module),
            jstr(&self.loc),
            self.span.start,
            self.span.end,
            optional(self.parent),
            optional(self.declaration),
            jstr(self.expansion),
            jstr(reason),
            jstr(repair),
            self.cause.is_none(),
            self.may_release,
            self.opaque
        )
    }
}

// Follow imports only when their declared bound permits it. A private body's
// present behavior cannot strengthen an interface that promises nothing.
pub(super) fn explain(
    root: &IrModule,
    deps: &[IrModule],
    map: Option<&SourceMap>,
    dep_maps: &std::collections::BTreeMap<String, SourceMap>,
    idx: usize,
) -> Trace {
    walk(root, deps, map, dep_maps, idx, None)
}

fn walk(
    root: &IrModule,
    deps: &[IrModule],
    map: Option<&SourceMap>,
    dep_maps: &std::collections::BTreeMap<String, SourceMap>,
    idx: usize,
    mut sites: Option<&mut Vec<Site>>,
) -> Trace {
    let first = &root.functions[idx];
    let mut work = VecDeque::from([(root, idx, vec![display(&first.name)])]);
    let mut visited = BTreeSet::new();
    let mut failure = None;
    let mut release = false;
    let mut opaque = false;
    while let Some((m, i, path)) = work.pop_front() {
        if !visited.insert((&m.name, i)) {
            continue;
        }
        let f = &m.functions[i];
        let source = if std::ptr::eq(root, m) {
            map
        } else {
            dep_maps.get(&m.name)
        };
        let mut record = |span, kind, op: &str| {
            if let Some(sites) = sites.as_deref_mut() {
                sites.push(Site {
                    module: m.name.clone(),
                    function: display(&f.name),
                    loc: location(m, source, span).0,
                    kind,
                    operation: op.to_owned(),
                });
            }
        };
        // Queue both kinds of callees in evaluation order. A blocked
        // import competes with allocations at this depth in the same order.
        let facts = visit_fn_effects(f, m, &mut |span, effect| {
            let (kind, op) = match effect {
                MemoryEffect::Call(id) => {
                    let mut chain = path.clone();
                    chain.push(display(&m.func(id).name));
                    work.push_back((m, id.0 as usize, chain));
                    return;
                }
                MemoryEffect::Import(name) => {
                    let mut symbol = name.to_owned();
                    let resolved = provider(root, deps, m, name, &mut symbol);
                    let mut chain = path.clone();
                    chain.push(symbol.clone());
                    match resolved {
                        Ok((dep, k)) => work.push_back((dep, k, chain)),
                        Err(kind) => {
                            record(span, kind, &symbol);
                            release = true;
                            opaque = true;
                            failure.get_or_insert((m, span, Some(kind), chain));
                        }
                    }
                    return;
                }
                MemoryEffect::Release(op) => return record(span, "possible_release", op),
                MemoryEffect::Grow(op) => ("growth_or_release", op),
                MemoryEffect::Allocate(op) => ("allocation", op),
                MemoryEffect::Opaque(op) => ("unknown_provider", op),
            };
            record(span, kind, op);
            failure.get_or_insert_with(|| {
                let mut chain = path.clone();
                chain.push(op.to_owned());
                (m, span, Some(op), chain)
            });
        });
        release |= facts.may_release;
        opaque |= facts.opaque_call;
    }
    let (m, span, cause, path) =
        failure.unwrap_or_else(|| (root, first.header_span, None, vec![display(&first.name)]));
    let map = if std::ptr::eq(root, m) {
        map
    } else {
        dep_maps.get(&m.name)
    };
    let origin = map.and_then(|m| m.origin(span));
    let (loc, span) = location(m, map, span);
    Trace {
        module: m.name.clone(),
        path,
        loc,
        span,
        cause,
        parent: origin.and_then(|o| o.parent),
        declaration: origin.and_then(|o| o.declaration),
        expansion: origin.map_or("beam", |o| o.expansion),
        may_release: release,
        opaque,
    }
}

pub(super) fn query(graph: &Graph, file: &str, name: &str, evidence: &str, json: bool) -> i32 {
    let m = &graph.entry;
    let Some(idx) = graph.function_index(name) else {
        eprintln!("unknown or ambiguous function {name}");
        return 1;
    };
    let f = &m.functions[idx];
    let mut sites = Vec::new();
    let trace = walk(
        m,
        &graph.deps,
        graph.map.as_ref(),
        &graph.dep_maps,
        idx,
        Some(&mut sites),
    );
    let scope = if graph.map.is_some() {
        "portable-k"
    } else {
        "beam"
    };
    if json {
        println!(
            r#"{{"file":{},{evidence},"scope":{},"fn":{},"declares_no_alloc":{},"effect":{},"memory_sites":[{}],"truncated":{}}}"#,
            jstr(file),
            jstr(scope),
            jstr(name),
            f.certify.no_alloc,
            trace.json(),
            sites.iter().map(Site::json).collect::<Vec<_>>().join(","),
            trace.opaque
        );
    } else {
        println!("{file}  {evidence}  {scope}");
        println!(
            "  possible release: {}  unknown provider: {}",
            trace.may_release, trace.opaque
        );
        trace.print();
        for site in sites {
            println!(
                "  {}.{}  {}  {}  {}",
                site.module, site.function, site.loc, site.kind, site.operation
            );
        }
        if trace.opaque {
            println!("  Stops at unbounded or unknown providers");
        }
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_one_checked_provider_can_extend_the_walk() {
        let mut root = laser_ir::elaborate_source("entry", "");
        let mut dep = laser_ir::elaborate_source("dep", "pub fn value() -> u32 { return 0 }");
        let f = &dep.functions[0];
        let import = laser_ir::ImportedFnMeta {
            module: "dep".to_owned(),
            name: f.name.clone(),
            params: vec![],
            ret_ty: f.ret_ty,
            facets: f.facets,
            certify: laser_ir::CertifySet {
                no_alloc: true,
                ..Default::default()
            },
            requires: vec![],
            ensures: vec![],
        };
        root.imported_fns.push(import.clone());
        let why = |root: &IrModule, deps: &[IrModule]| {
            provider(root, deps, root, "value", &mut String::new()).err()
        };
        assert_eq!(why(&root, &[]), Some("unresolved_import"));
        assert_eq!(
            why(&root, std::slice::from_ref(&dep)),
            Some("unbounded_import")
        );
        dep.functions[0].certify.no_alloc = true;
        let deps = std::slice::from_ref(&dep);
        assert_eq!(why(&root, deps), None);
        assert_eq!(
            why(&root, &[dep.clone(), dep.clone()]),
            Some("ambiguous_import")
        );
        root.name = "dep".into();
        assert_eq!(why(&root, deps), Some("ambiguous_import"));
        root.name = "entry".into();
        root.imported_fns.push(import);
        assert_eq!(why(&root, deps), Some("ambiguous_import"));
    }
}
