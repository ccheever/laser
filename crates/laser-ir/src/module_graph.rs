//! Multi-module dependency graph (`use mod.{A, B}`), strict acyclic DAG check, unused-import
//! enforcement (Go/Roc rules), and interface-only cross-module elaboration (`LLP 0011 §3.1`).
//!
//! @ref LLP 0011#31-stage-0-implementation-fork--evolve-cratesibex-ts — acyclic module DAG

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use laser_syntax::{Item, ParamMode, Span};

use crate::elaborate::elaborate_module;
use laser_syntax::compact::SourceMap;
use crate::ir::{ConstVal, IrModule};
use crate::types::{CertifySet, Diagnostic, FacetSet, LayoutKind, Severity, Ty};

/// Public exported interface of a compiled module (`.lsri` in-memory view).
#[derive(Clone, Debug, Default)]
pub struct ModuleInterface {
    pub name: String,
    pub record_names: Vec<String>,
    /// Record slots usable in native K signatures, including imported
    /// declarations that are deliberately absent from the export table.
    pub native_slots: Option<BTreeMap<crate::RecordId, ExportedRecord>>,
    pub sum_names: Vec<String>,
    pub consts: BTreeMap<String, ExportedConst>,
    pub records: BTreeMap<String, ExportedRecord>,
    pub sums: BTreeMap<String, ExportedSum>,
    pub functions: BTreeMap<String, ExportedFn>,
}

#[derive(Clone, Debug)]
pub struct ExportedConst {
    pub defining_mod: String,
    pub name: String,
    pub ty: Ty,
    pub value: ConstVal,
}

#[derive(Clone, Debug)]
pub struct ExportedRecord {
    pub defining_mod: String,
    pub offsets: Vec<u32>,
    pub name: String,
    pub layout_kind: LayoutKind,
    pub layout_request: Option<Vec<u32>>,
    pub export_abi: bool,
    pub fields: Vec<(String, Ty)>,
    pub size: u32,
    pub align: u32,
}

impl ExportedRecord {
    pub(crate) fn from_def(module: &str, r: &crate::RecordDef) -> Self {
        Self {
            defining_mod: r.defining_mod.as_deref().unwrap_or(module).to_string(),
            name: r.name.clone(),
            layout_kind: r.layout_kind,
            layout_request: r.layout_request.clone(),
            export_abi: r.export_abi,
            fields: r.fields.iter().map(|f| (f.name.clone(), f.ty)).collect(),
            offsets: r.fields.iter().map(|f| f.offset).collect(),
            size: r.size,
            align: r.align,
        }
    }

    // The importing module gives its private copy no ABI visibility.
    // Visibility is checked on the original edge, outside type identity.
    pub(crate) fn same_declaration(&self, other: &Self) -> bool {
        self.defining_mod == other.defining_mod
            && self.name == other.name
            && self.layout_kind == other.layout_kind
            && self.layout_request == other.layout_request
            && self.fields == other.fields
            && self.offsets == other.offsets
            && self.size == other.size
            && self.align == other.align
    }
}

#[derive(Clone, Debug)]
pub struct ExportedSum {
    pub name: String,
    pub variants: Vec<(u32, String, Vec<(String, Ty)>)>,
}

#[derive(Clone, Debug)]
pub struct ExportedFn {
    pub name: String,
    pub params: Vec<(String, ParamMode, Ty, bool)>,
    pub ret_ty: Ty,
    pub facets: FacetSet,
    pub certify: CertifySet,
    pub requires: Vec<crate::ir::PureExpr>,
    pub ensures: Vec<crate::ir::PureExpr>,
}

/// Complete multi-module elaborated program in strict topological order (deps before dependents).
#[derive(Clone, Debug)]
pub struct ProgramIr {
    /// Original K coordinates, kept outside semantic hashes. Empty for Beam.
    pub k_sources: BTreeMap<String, SourceMap>,
    pub modules: Vec<IrModule>,
    /// For each module index, its direct imported dependency module names.
    pub direct_deps: Vec<Vec<String>>,
    pub diagnostics: Vec<Diagnostic>,
}

impl ProgramIr {
    pub fn has_errors(&self) -> bool {
        self.diagnostics.iter().any(|d| d.severity == Severity::Error)
            || self.modules.iter().any(|m| m.has_errors())
    }
}

/// Extract public exported interface summary from an elaborated module.
pub fn extract_interface(m: &IrModule) -> ModuleInterface {
    let mut iface = ModuleInterface {
        name: m.name.clone(),
        record_names: m.records.iter().map(|r| r.name.clone()).collect(),
        sum_names: m.sums.iter().map(|s| s.name.clone()).collect(),
        ..Default::default()
    };
    for c in &m.consts {
        if c.is_pub {
            iface.consts.insert(
                c.name.clone(),
                ExportedConst {
                    defining_mod: m.name.clone(),
                    name: c.name.clone(),
                    ty: c.ty,
                    value: c.value.clone(),
                },
            );
        }
    }
    for r in &m.records {
        if r.is_pub || r.export_abi {
            iface
                .records
                .insert(r.name.clone(), ExportedRecord::from_def(&m.name, r));
        }
    }
    for s in &m.sums {
        if s.is_pub {
            iface.sums.insert(
                s.name.clone(),
                ExportedSum {
                    name: s.name.clone(),
                    variants: s
                        .variants
                        .iter()
                        .map(|v| (v.tag, v.name.clone(), v.fields.clone()))
                        .collect(),
                },
            );
        }
    }
    for f in &m.functions {
        if f.is_pub || f.export_abi {
            iface.functions.insert(
                f.name.clone(),
                ExportedFn {
                    name: f.name.clone(),
                    params: f
                        .params
                        .iter()
                        .map(|pid| {
                            let l = &f.locals[pid.0 as usize];
                            (l.name.clone(), l.mode, l.ty, l.is_project)
                        })
                        .collect(),
                    ret_ty: f.ret_ty,
                    facets: f.facets,
                    certify: f.certify,
                    requires: f.requires.clone(),
                    ensures: f.ensures.clone(),
                },
            );
        }
    }
    iface
}

/// Locate the `std/` library directory by explicit override, `LASER_STD_DIR` env var, or walking
/// up ancestors from `start_dir` (and the current working directory) for a `std/` folder.
pub fn resolve_std_dir(start_dir: &Path, explicit: Option<&Path>) -> Option<std::path::PathBuf> {
    if let Some(p) = explicit {
        if p.is_dir() {
            return Some(p.to_path_buf());
        }
    }
    if let Ok(env_p) = std::env::var("LASER_STD_DIR") {
        let p = std::path::PathBuf::from(env_p);
        if p.is_dir() {
            return Some(p);
        }
    }
    let abs_start = fs::canonicalize(start_dir).unwrap_or_else(|_| start_dir.to_path_buf());
    for anc in abs_start.ancestors() {
        let cand = anc.join("std");
        if cand.is_dir() {
            return Some(cand);
        }
    }
    if let Ok(cwd) = std::env::current_dir() {
        for anc in cwd.ancestors() {
            let cand = anc.join("std");
            if cand.is_dir() {
                return Some(cand);
            }
        }
    }
    None
}

/// Load a multi-file Beam program starting from `entry_file`, discovering local `use mod.{...}`
/// and `use std.<mod>.{...}` dependencies, checking acyclicity, and elaborating in topo order.
pub fn load_program_from_disk(entry_file: &Path) -> Result<ProgramIr, String> {
    load_program_from_disk_with_std(entry_file, None)
}

/// Load a multi-file Beam program starting from `entry_file` with an optional explicit `--std-dir`.
pub fn load_program_from_disk_with_std(
    entry_file: &Path,
    std_dir: Option<&Path>,
) -> Result<ProgramIr, String> {
    if entry_file.extension().is_some_and(|e| e == "lsrk") {
        return crate::load_k_program(entry_file);
    }
    let base_dir = entry_file.parent().unwrap_or_else(|| Path::new("."));
    let entry_name = entry_file
        .file_stem()
        .and_then(|s| s.to_str())
        .ok_or_else(|| format!("invalid entry filename: {}", entry_file.display()))?
        .to_string();
    let resolved_std = resolve_std_dir(base_dir, std_dir);
    let mut sources = BTreeMap::new();
    let mut queue = vec![entry_name];
    while let Some(mod_name) = queue.pop() {
        if sources.contains_key(&mod_name) {
            continue;
        }
        let full = if let Some(std_rest) = mod_name.strip_prefix("std.") {
            let rel_std = std_rest.replace('.', "/") + ".lsr";
            let local_cand = base_dir.join(format!("std/{rel_std}"));
            if local_cand.is_file() {
                local_cand
            } else if let Some(ref sd) = resolved_std {
                sd.join(&rel_std)
            } else {
                local_cand
            }
        } else {
            let rel_path = mod_name.replace('.', "/") + ".lsr";
            base_dir.join(&rel_path)
        };
        let src = fs::read_to_string(&full)
            .map_err(|e| format!("failed to read module `{mod_name}` at `{}`: {e}", full.display()))?;
        let parsed = laser_syntax::parse(&src);
        for item in &parsed.ast.items {
            if let Item::Use(u) = item {
                let dep = u.path.join(".");
                if let Some(std_rest) = dep.strip_prefix("std.") {
                    // Virtual `std.seam` has no `.lsr` file; load real `std/*.lsr` modules when present!
                    let rel_std = std_rest.replace('.', "/") + ".lsr";
                    let exists = base_dir.join(format!("std/{rel_std}")).is_file()
                        || resolved_std.as_ref().is_some_and(|sd| sd.join(&rel_std).is_file());
                    if exists && !sources.contains_key(&dep) {
                        queue.push(dep);
                    }
                } else if !sources.contains_key(&dep) {
                    queue.push(dep);
                }
            }
        }
        sources.insert(mod_name, src);
    }
    Ok(elaborate_program(&sources))
}

/// Load every `.lsr` file inside `dir` PLUS any transitive `use std.*` modules it imports.
pub fn load_program_dir_with_std(dir: &Path, std_dir: Option<&Path>) -> Result<ProgramIr, String> {
    let resolved_std = resolve_std_dir(dir, std_dir);
    let mut sources = BTreeMap::new();
    let mut queue = Vec::new();
    let rd = fs::read_dir(dir).map_err(|e| format!("failed to read dir `{}`: {e}", dir.display()))?;
    for ent in rd.flatten() {
        let fp = ent.path();
        if fp.extension().and_then(|e| e.to_str()) == Some("lsr") {
            if let (Some(stem), Ok(src)) = (
                fp.file_stem().and_then(|s| s.to_str()),
                fs::read_to_string(&fp),
            ) {
                let parsed = laser_syntax::parse(&src);
                for item in &parsed.ast.items {
                    if let Item::Use(u) = item {
                        let dep = u.path.join(".");
                        if let Some(std_rest) = dep.strip_prefix("std.") {
                            let rel_std = std_rest.replace('.', "/") + ".lsr";
                            let exists = dir.join(format!("std/{rel_std}")).is_file()
                                || resolved_std.as_ref().is_some_and(|sd| sd.join(&rel_std).is_file());
                            if exists {
                                queue.push(dep);
                            }
                        }
                    }
                }
                sources.insert(stem.to_string(), src);
            }
        }
    }
    // @ref LLP 0038.000#object-identity — a successful zero-module build
    // can mask accidentally giving the Beam loader a K source directory.
    if sources.is_empty() {
        return Err(format!(
            "no readable .lsr modules in {}. For Laser K, pass a .lsrk entry file",
            dir.display()
        ));
    }
    while let Some(mod_name) = queue.pop() {
        if sources.contains_key(&mod_name) {
            continue;
        }
        let Some(std_rest) = mod_name.strip_prefix("std.") else {
            continue;
        };
        let rel_std = std_rest.replace('.', "/") + ".lsr";
        let full = if dir.join(format!("std/{rel_std}")).is_file() {
            dir.join(format!("std/{rel_std}"))
        } else if let Some(ref sd) = resolved_std {
            sd.join(&rel_std)
        } else {
            continue;
        };
        let src = fs::read_to_string(&full)
            .map_err(|e| format!("failed to read module `{mod_name}` at `{}`: {e}", full.display()))?;
        let parsed = laser_syntax::parse(&src);
        for item in &parsed.ast.items {
            if let Item::Use(u) = item {
                let dep = u.path.join(".");
                if let Some(sr) = dep.strip_prefix("std.") {
                    let rs = sr.replace('.', "/") + ".lsr";
                    let exists = resolved_std.as_ref().is_some_and(|sd| sd.join(&rs).is_file());
                    if exists && !sources.contains_key(&dep) {
                        queue.push(dep);
                    }
                }
            }
        }
        sources.insert(mod_name, src);
    }
    Ok(elaborate_program(&sources))
}

/// Elaborate an in-memory map of `(module_name -> source)` in strict topological order,
/// checking for import cycles (`LSR0201`), missing exported symbols (`LSR0203`), and unused
/// imports (`LSR0202`).
pub fn elaborate_program(sources: &BTreeMap<String, String>) -> ProgramIr {
    let mut parsed_deps = BTreeMap::new();
    for (name, src) in sources {
        let tree = laser_syntax::parse(src).ast;
        let mut deps = Vec::new();
        for item in &tree.items {
            if let Item::Use(u) = item {
                let dep = u.path.join(".");
                // Virtual `std.seam` is omitted unless backed by a real source module in `sources`.
                if !dep.starts_with("std.") || sources.contains_key(&dep) {
                    deps.push((dep, u.symbols.clone(), u.span));
                }
            }
        }
        parsed_deps.insert(name.clone(), deps);
    }

    elaborate_sources(sources, BTreeMap::new(), parsed_deps, 1, false, None)
}

type Dependencies = BTreeMap<String, Vec<(String, Vec<String>, Span)>>;

pub(crate) fn elaborate_sources(
    sources: &BTreeMap<String, String>,
    k_sources: BTreeMap<String, SourceMap>,
    parsed_deps: Dependencies,
    workers: usize,
    native_records: bool,
    host: Option<&crate::k_program::HostScope>,
) -> ProgramIr {
    let k = !k_sources.is_empty();
    let mut diags = Vec::new();
    // Topological sort (DFS 3-color cycle detection: 0=unvisited, 1=visiting, 2=done).
    let mut color: BTreeMap<String, u8> = BTreeMap::new();
    let mut stack: Vec<String> = Vec::new();
    let mut topo: Vec<String> = Vec::new();

    fn dfs(
        node: &str,
        parsed_deps: &Dependencies,
        sources: &BTreeMap<String, String>,
        color: &mut BTreeMap<String, u8>,
        stack: &mut Vec<String>,
        topo: &mut Vec<String>,
        diags: &mut Vec<Diagnostic>,
        maps: &BTreeMap<String, SourceMap>,
    ) {
        color.insert(node.to_string(), 1);
        stack.push(node.to_string());
        if let Some(deps) = parsed_deps.get(node) {
            for (dep, _, sp) in deps {
                if !sources.contains_key(dep) {
                    diags.push(Diagnostic {
                        code: "LSR0200",
                        severity: Severity::Error,
                        span: *sp,
                        message: format!("unknown imported module `{dep}`"),
                        hint: None,
                    });
                    continue;
                }
                match color.get(dep).copied().unwrap_or(0) {
                    0 => dfs(dep, parsed_deps, sources, color, stack, topo, diags, maps),
                    1 => {
                        let cycle_start = stack.iter().position(|s| s == dep).unwrap_or(0);
                        let mut chain: Vec<&str> =
                            stack[cycle_start..].iter().map(String::as_str).collect();
                        chain.push(dep.as_str());
                        diags.push(Diagnostic {
                            code: "LSR0201",
                            severity: Severity::Error,
                            span: *sp,
                            message: format!(
                                "{}cyclic module import detected: {} (Laser v2 requires a strict acyclic module DAG)",
                                maps.get(node).and_then(|m| m.origin(*sp)).map_or_else(String::new,
                                    |o| format!("{node}.lsrk: K line {}: ", o.line)),
                                chain.join(" -> ")
                            ),
                            hint: Some("Extract shared types into a lower leaf module.".into()),
                        });
                    }
                    _ => {}
                }
            }
        }
        stack.pop();
        color.insert(node.to_string(), 2);
        topo.push(node.to_string());
    }

    for name in sources.keys() {
        if color.get(name).copied().unwrap_or(0) == 0 {
            dfs(name, &parsed_deps, sources, &mut color, &mut stack, &mut topo, &mut diags, &k_sources);
        }
    }

    // @ref LLP 0034.004#parallel-source-processing — compute against
    // immutable dependency interfaces. Keep DFS order for diagnostics,
    // cycles and object publication regardless of the shape of each wave.
    let mut interfaces = BTreeMap::<String, ModuleInterface>::new();
    let mut results: Vec<(usize, IrModule, Vec<String>, Vec<Diagnostic>)> = Vec::with_capacity(topo.len());
    let parallel = k && diags.is_empty() && workers > 1 && topo.len() >= 8;
    let groups = dependency_groups(&topo, &parsed_deps, parallel);
    for group in groups {
        let ready = crate::k_program::map_ready(&group, workers, |&index| {
            let name = &topo[index];
            let (ir, dep_names, global) = elaborate_one(
                name,
                &sources[name],
                &parsed_deps,
                &interfaces,
                k,
                host,
                |dep, sym| {
                    results
                        .iter()
                        .find(|(_, m, ..)| m.name == dep)
                        .and_then(|(_, m, ..)| crate::k_program::exclusion(m, sym, native_records))
                },
            );
            let iface = if k {
                crate::k_program::interface(&ir, native_records)
            } else {
                extract_interface(&ir)
            };
            (index, ir, dep_names, iface, global)
        });
        for (index, ir, deps, iface, errors) in ready {
            interfaces.insert(ir.name.clone(), iface);
            results.push((index, ir, deps, errors));
        }
    }
    results.sort_unstable_by_key(|r| r.0);
    let mut modules = Vec::with_capacity(results.len());
    let mut direct_deps = Vec::with_capacity(results.len());
    for (_, ir, deps, errors) in results {
        modules.push(ir);
        direct_deps.push(deps);
        diags.extend(errors);
    }
    ProgramIr { k_sources, modules, direct_deps, diagnostics: diags }
}

fn dependency_groups(topo: &[String], deps: &Dependencies, parallel: bool) -> Vec<Vec<usize>> {
    if !parallel {
        return (0..topo.len()).map(|i| vec![i]).collect();
    }
    let mut depths = BTreeMap::<&str, usize>::new();
    let mut groups: Vec<Vec<usize>> = Vec::new();
    for (i, name) in topo.iter().enumerate() {
        let depth = deps[name].iter().map(|(dep, ..)| depths[dep.as_str()] + 1).max().unwrap_or(0);
        if depth == groups.len() {
            groups.push(Vec::new());
        }
        groups[depth].push(i);
        depths.insert(name, depth);
    }
    groups
}

fn elaborate_one(
    name: &str,
    src: &str,
    parsed_deps: &Dependencies,
    interfaces: &BTreeMap<String, ModuleInterface>,
    k: bool,
    host: Option<&crate::k_program::HostScope>,
    exclusion: impl Fn(&str, &str) -> Option<String>,
) -> (IrModule, Vec<String>, Vec<Diagnostic>) {
    let mut imported_ifaces: Vec<(ModuleInterface, Vec<String>, Span)> = Vec::new();
    let mut dep_names = Vec::new();
    let mut import_errors = Vec::new();
    if let Some(deps) = parsed_deps.get(name) {
        for (dep, syms, sp) in deps {
            if let Some(iface) = interfaces.get(dep) {
                dep_names.push(dep.clone());
                // Verify every explicitly listed symbol is actually exported by `dep`!
                let mut admitted = Vec::new();
                for sym in syms {
                    let exists = iface.consts.contains_key(sym)
                        || iface.records.contains_key(sym)
                        || iface.sums.contains_key(sym)
                        || iface.functions.contains_key(sym);
                    if exists || !k {
                        admitted.push(sym.clone());
                    }
                    if !exists {
                        // @ref LLP 0041.002#import-failures — rejected names
                        // are never admitted, so cannot also be unused.
                        if let Some(why) = k.then(|| exclusion(dep, sym)).flatten() {
                            import_errors.push(Diagnostic {
                                code: "LSR0203",
                                severity: Severity::Error,
                                span: *sp,
                                message: format!("public symbol {dep}.{sym} cannot be imported into K because {why}"),
                                hint: Some("Keep the call in its defining module or expose a scalar result with scalar or slice arguments.".into()),
                            });
                            continue;
                        }
                        import_errors.push(Diagnostic {
                            code: "LSR0203",
                            severity: Severity::Error,
                            span: *sp,
                            message: format!("module `{dep}` does not export public symbol `{sym}`"),
                            hint: Some(if k {
                                "Import a pub function with scalar or slice parameters and a scalar result.".into()
                            } else {
                                "Mark the symbol `pub` in the defining module.".into()
                            }),
                        });
                    }
                }
                imported_ifaces.push((iface.clone(), admitted, *sp));
            }
        }
    }
    // @ref LLP 0043.041.001#disjoint-bindings — the sibling graph
    // has the target width but only its entry sees operation names.
    let root = host.filter(|scope| scope.entry == name);
    if let Some(scope) = root {
        let names = scope.operations.iter().map(|(n, _)| n.clone()).collect();
        imported_ifaces.push((scope.provider.clone(), names, Span::default()));
    }
    let (mut ir, used_imports) = match host {
        Some(scope) => crate::elaborate_k(name, src, &imported_ifaces, scope.width),
        None => elaborate_module(name, src, &imported_ifaces, k),
    };
    if k {
        ir.diagnostics.append(&mut import_errors);
    }
    if let Some(scope) = root {
        // Host declarations have no generated span. Report their
        // original line directly, outside the sibling source map.
        imported_ifaces.pop();
        for (op, line) in &scope.operations {
            if !used_imports.contains(op) {
                import_errors.push(Diagnostic {
                    code: "LSR0202",
                    severity: Severity::Error,
                    span: Span::default(),
                    message: format!("{name}.lsrk:{line}: unused host operation {op}"),
                    hint: None,
                });
            }
        }
    }
    // Go rule: unused explicit imports are compile errors (`LSR0202`)!
    let used_set: BTreeSet<&str> = used_imports.iter().map(String::as_str).collect();
    for (iface, syms, sp) in &imported_ifaces {
        for sym in syms {
            if !used_set.contains(sym.as_str()) {
                ir.diagnostics.push(Diagnostic {
                    code: "LSR0202",
                    severity: Severity::Error,
                    span: *sp,
                    message: format!(
                        "unused import `{sym}` from module `{}` (Go/Roc hygiene rule)",
                        iface.name
                    ),
                    hint: Some(if k {
                        format!("Remove `{sym}` from the import of {}.lsrk.", iface.name)
                    } else {
                        format!("Remove `{sym}` from `use {}.{{...}}`.", iface.name)
                    }),
                });
            }
        }
    }
    (ir, dep_names, import_errors)
}
