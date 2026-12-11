//! Multi-module dependency graph (`use mod.{A, B}`), strict acyclic DAG check, unused-import
//! enforcement (Go/Roc rules), and interface-only cross-module elaboration (`LLP 0011 §3.1`).
//!
//! @ref LLP 0011#31-stage-0-implementation-fork--evolve-cratesibex-ts — acyclic module DAG

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use laser_syntax::{Item, ParamMode, Span};

use crate::elaborate::elaborate_source_with_imports;
use crate::ir::{ConstVal, IrModule};
use crate::types::{CertifySet, Diagnostic, FacetSet, LayoutKind, Severity, Ty};

/// Public exported interface of a compiled module (`.lsri` in-memory view).
#[derive(Clone, Debug, Default)]
pub struct ModuleInterface {
    pub name: String,
    pub record_names: Vec<String>,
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
    pub name: String,
    pub layout_kind: LayoutKind,
    pub export_abi: bool,
    pub fields: Vec<(String, Ty)>,
    pub size: u32,
    pub align: u32,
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
}

/// Complete multi-module elaborated program in strict topological order (deps before dependents).
#[derive(Clone, Debug)]
pub struct ProgramIr {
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
            iface.records.insert(
                r.name.clone(),
                ExportedRecord {
                    name: r.name.clone(),
                    layout_kind: r.layout_kind,
                    export_abi: r.export_abi,
                    fields: r.fields.iter().map(|f| (f.name.clone(), f.ty)).collect(),
                    size: r.size,
                    align: r.align,
                },
            );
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
                },
            );
        }
    }
    iface
}

/// Load a multi-file Beam program starting from `entry_file`, discovering local `use mod.{...}`
/// dependencies in the same directory tree, checking acyclicity, and elaborating in topo order.
pub fn load_program_from_disk(entry_file: &Path) -> Result<ProgramIr, String> {
    let base_dir = entry_file.parent().unwrap_or_else(|| Path::new("."));
    let entry_name = entry_file
        .file_stem()
        .and_then(|s| s.to_str())
        .ok_or_else(|| format!("invalid entry filename: {}", entry_file.display()))?
        .to_string();
    let mut sources = BTreeMap::new();
    let mut queue = vec![entry_name];
    while let Some(mod_name) = queue.pop() {
        if sources.contains_key(&mod_name) {
            continue;
        }
        let rel_path = mod_name.replace('.', "/") + ".lsr";
        let full = base_dir.join(&rel_path);
        let src = fs::read_to_string(&full)
            .map_err(|e| format!("failed to read module `{mod_name}` at `{}`: {e}", full.display()))?;
        let parsed = laser_syntax::parse(&src);
        for item in &parsed.ast.items {
            if let Item::Use(u) = item {
                let dep = u.path.join(".");
                // Builtin `std.*` namespaces are virtual until Phase 2 stdlib files land.
                if !dep.starts_with("std.") && !sources.contains_key(&dep) {
                    queue.push(dep);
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
    let mut diags = Vec::new();
    let mut parsed_deps: BTreeMap<String, Vec<(String, Vec<String>, Span)>> = BTreeMap::new();

    for (name, src) in sources {
        let p = laser_syntax::parse(src);
        let mut deps = Vec::new();
        for item in &p.ast.items {
            if let Item::Use(u) = item {
                let dep = u.path.join(".");
                if !dep.starts_with("std.") {
                    deps.push((dep, u.symbols.clone(), u.span));
                }
            }
        }
        parsed_deps.insert(name.clone(), deps);
    }

    // Topological sort (DFS 3-color cycle detection: 0=unvisited, 1=visiting, 2=done).
    let mut color: BTreeMap<String, u8> = BTreeMap::new();
    let mut stack: Vec<String> = Vec::new();
    let mut topo: Vec<String> = Vec::new();

    fn dfs(
        node: &str,
        parsed_deps: &BTreeMap<String, Vec<(String, Vec<String>, Span)>>,
        sources: &BTreeMap<String, String>,
        color: &mut BTreeMap<String, u8>,
        stack: &mut Vec<String>,
        topo: &mut Vec<String>,
        diags: &mut Vec<Diagnostic>,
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
                    0 => dfs(dep, parsed_deps, sources, color, stack, topo, diags),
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
                                "cyclic module import detected: {} (Laser v2 requires a strict acyclic module DAG)",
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
            dfs(name, &parsed_deps, sources, &mut color, &mut stack, &mut topo, &mut diags);
        }
    }

    // Elaborate each module in topological order using ONLY imported `.lsri` interfaces!
    let mut interfaces: BTreeMap<String, ModuleInterface> = BTreeMap::new();
    let mut modules = Vec::new();
    let mut direct_deps = Vec::new();

    for name in topo {
        let src = &sources[&name];
        let mut imported_ifaces: Vec<(ModuleInterface, Vec<String>, Span)> = Vec::new();
        let mut dep_names = Vec::new();
        if let Some(deps) = parsed_deps.get(&name) {
            for (dep, syms, sp) in deps {
                if let Some(iface) = interfaces.get(dep) {
                    dep_names.push(dep.clone());
                    // Verify every explicitly listed symbol is actually exported by `dep`!
                    for sym in syms {
                        let exists = iface.consts.contains_key(sym)
                            || iface.records.contains_key(sym)
                            || iface.sums.contains_key(sym)
                            || iface.functions.contains_key(sym);
                        if !exists {
                            diags.push(Diagnostic {
                                code: "LSR0203",
                                severity: Severity::Error,
                                span: *sp,
                                message: format!("module `{dep}` does not export public symbol `{sym}`"),
                                hint: Some("Mark the symbol `pub` in the defining module.".into()),
                            });
                        }
                    }
                    imported_ifaces.push((iface.clone(), syms.clone(), *sp));
                }
            }
        }

        let (mut ir, used_imports) = elaborate_source_with_imports(&name, src, &imported_ifaces);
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
                        hint: Some(format!("Remove `{sym}` from `use {}.{{...}}`.", iface.name)),
                    });
                }
            }
        }
        let iface = extract_interface(&ir);
        interfaces.insert(name.clone(), iface);
        modules.push(ir);
        direct_deps.push(dep_names);
    }

    ProgramIr {
        modules,
        direct_deps,
        diagnostics: diags,
    }
}
