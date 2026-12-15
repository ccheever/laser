//! Read-only effect explanations from the verifier's own exhaustive scan.
//! @ref LLP 0034.007#first-product — show one shortest path in source order.
use crate::{format_span_loc, jstr, std_dir_arg, verify_cmd::load_graph};
use laser_ir::IrModule;
use laser_syntax::{Span, compact::SourceMap};
use laser_verify::scan_fn_effects_exhaustive;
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
            Some("Arena.push") => (
                "K_ALLOC_GROW",
                "a full arena can request heap storage",
                "use fixed backing or move growth to preparation",
            ),
            Some("import") => (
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
        let facts = scan_fn_effects_exhaustive(f, m);
        release |= facts.may_release;
        opaque |= facts.opaque_call;
        if let Some((span, cause)) = facts.allocation {
            let mut chain = path.clone();
            chain.push(cause.to_string());
            failure.get_or_insert((m, span, Some(cause), chain));
        }
        for id in facts.local_calls {
            let mut chain = path.clone();
            chain.push(display(&m.func(id).name));
            work.push_back((m, id.0 as usize, chain));
        }
        for (name, span) in facts.imp_calls.iter().zip(facts.import_sites) {
            let mut chain = path.clone();
            let import = m.imported_fns.iter().find(|a| a.name == *name);
            chain.push(import.map_or_else(|| name.clone(), |a| format!("{}.{}", a.module, a.name)));
            let resolved = import
                .filter(|a| a.certify.no_alloc)
                .and_then(|a| deps.iter().find(|d| d.name == a.module))
                .and_then(|d| {
                    d.functions
                        .iter()
                        .position(|f| f.name == *name)
                        .map(|idx| (d, idx))
                });
            if let Some((dep, k)) = resolved {
                work.push_back((dep, k, chain));
            } else {
                release = true;
                opaque = true;
                failure.get_or_insert((m, span, Some("import"), chain));
            }
        }
    }
    let (m, span, cause, path) =
        failure.unwrap_or_else(|| (root, first.header_span, None, vec![display(&first.name)]));
    let map = if std::ptr::eq(root, m) { map } else { dep_maps.get(&m.name) };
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

pub(super) fn query(args: &[String], json: bool) -> i32 {
    let [file, name, ..] = args else {
        eprintln!("usage: laser query effects <file> <function> [--json]");
        return 2;
    };
    let graph = match load_graph(file, std_dir_arg(args).as_deref()) {
        Ok(g) => g,
        Err(e) => {
            eprintln!("{e}");
            return 2;
        }
    };
    let m = &graph.entry;
    if m.has_errors() || !graph.errors.is_empty() {
        eprintln!("cannot report effects for an invalid graph. Run laser check {file}");
        return 1;
    }
    let Some(idx) = graph.function_index(name) else {
        eprintln!("unknown or ambiguous function {name}");
        return 1;
    };
    let f = &m.functions[idx];
    let trace = explain(m, &graph.deps, graph.map.as_ref(), &graph.dep_maps, idx);
    let revision = graph.revision();
    let scope = if graph.map.is_some() {
        "portable-k"
    } else {
        "beam"
    };
    if json {
        println!(
            r#"{{"file":{},"revision":{},"scope":{},"fn":{},"declares_no_alloc":{},"effect":{}}}"#,
            jstr(file),
            jstr(&revision),
            jstr(scope),
            jstr(name),
            f.certify.no_alloc,
            trace.json()
        );
    } else {
        println!("{file}  {}  {scope}", &revision[..12]);
        trace.print();
    }
    0
}
