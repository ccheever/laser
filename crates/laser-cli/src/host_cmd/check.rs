//! @ref LLP 0043.034.000#operational-rules — only listed operations
//! become imports. Keep the call graph visible to all ownership checks.
use crate::Target;
use laser_ir::*;
use laser_syntax::{ParamMode, Span, compact};
use laser_verify::contracts::scan_fn_effects_exhaustive;

fn scalar(name: &str) -> Result<Ty, String> {
    Ok(Ty::Scalar(match name {
        "bool" => ScalarTy::Bool,
        "u8" => ScalarTy::U8,
        "u32" => ScalarTy::U32,
        "i32" => ScalarTy::I32,
        "u64" => ScalarTy::U64,
        "i64" => ScalarTy::I64,
        _ => {
            return Err(format!(
                "expected a fixed-width integer or bool in a host signature, got {name}"
            ));
        }
    }))
}

fn input(name: &str) -> Result<Ty, String> {
    let elem = match name {
        "Slice[u8]" => ScalarTy::U8,
        "Slice[u32]" => ScalarTy::U32,
        _ => return scalar(name),
    };
    Ok(Ty::Slice {
        elem,
        writable: false,
    })
}

pub(crate) fn reserved(name: &str) -> bool {
    lookup_pure_builtin(name).is_some()
        || matches!(
            name,
            "fixed_new"
                | "arena_new"
                | "pool_new"
                | "shr_arith"
                | "as_u8"
                | "as_u32"
                | "as_u64"
                | "as_i32"
                | "as_i64"
                | "sext_i8_i32"
                | "sext_i16_i32"
                | "cage_load"
                | "cage_store_barrier"
                | "v128_load_u"
                | "v256_load_u"
                | "v128_or"
                | "v128_all_ascii"
                | "usize_from_u32"
                | "usize_from_u64"
                | "u32_from_usize"
        )
}

// @ref LLP 0043.041.001#disjoint-bindings — an operation has a K
// declaration line, but no span in the translated module.
pub(super) struct Checked {
    pub(super) module: IrModule,
    declarations: std::collections::BTreeMap<String, usize>,
}

impl Checked {
    pub(super) fn at_operation(&self, name: &str, msg: String) -> String {
        match self.declarations.get(name) {
            Some(line) => format!("{}.lsrk:{line}: {msg}", self.module.name),
            None => msg,
        }
    }
}

pub(super) fn resolve(
    path: &std::path::Path,
    name: &str,
    source: &str,
    target: Target,
) -> Result<Checked, String> {
    let (input_module, ops) = compact::native_host(source)?;
    let graph = input_module
        .ast
        .items
        .iter()
        .any(|i| matches!(i, laser_syntax::Item::Use(_)));
    let mut provider = ModuleInterface {
        name: "$host".into(),
        ..Default::default()
    };
    let mut names = Vec::new();
    for (line, op) in ops {
        let at = |msg: String| {
            if graph {
                format!("{name}.lsrk:{line}: {msg}")
            } else {
                msg
            }
        };
        let params = op
            .args
            .into_iter()
            .map(|(n, t)| Ok((n, ParamMode::In, input(&t).map_err(at)?, false)))
            .collect::<Result<Vec<_>, String>>()?;
        let f = ExportedFn {
            name: op.name.clone(),
            params,
            ret_ty: scalar(&op.result).map_err(at)?,
            facets: FacetSet {
                may_gc: true,
                ..Default::default()
            },
            certify: Default::default(),
            requires: vec![],
            ensures: vec![],
        };
        if reserved(&op.name) || provider.functions.insert(op.name.clone(), f).is_some() {
            return Err(at(format!(
                "duplicate or reserved host operation {}",
                op.name
            )));
        }
        names.push((op.name, line));
    }
    // @ref LLP 0043.041.001#scope — keep the file-free path for a
    // standalone entry. Both paths must pass the same effect checks.
    let mut declarations = Default::default();
    let (m, used) = if graph {
        declarations = names.iter().cloned().collect();
        (
            load_k_host(path, name, input_module, provider, names, target.width())?,
            None,
        )
    } else {
        let names = names.into_iter().map(|(n, _)| n).collect();
        let (m, used) = elaborate_k(
            name,
            &input_module.beam,
            &[(provider, names, Span::default())],
            target.width(),
        );
        check_errors(&m, &input_module.map, source)?;
        (m, Some(used))
    };
    let checked = Checked {
        module: m,
        declarations,
    };
    check_bindings(&checked, used.as_ref())?;
    effects(&checked.module)?;
    Ok(checked)
}

fn check_errors(m: &IrModule, map: &compact::SourceMap, source: &str) -> Result<(), String> {
    if m.has_errors() {
        return Err(m
            .diagnostics
            .iter()
            .map(|d| {
                let loc = map
                    .origin(d.span)
                    .map(|o| {
                        format!(
                            "line {}: ",
                            crate::byte_offset_to_line_col(source, o.span.start).0
                        )
                    })
                    .unwrap_or_default();
                format!("{loc}{} {}", d.code, d.message)
            })
            .collect::<Vec<_>>()
            .join("\n"));
    }
    Ok(())
}

fn check_bindings(
    checked: &Checked,
    used: Option<&std::collections::BTreeSet<String>>,
) -> Result<(), String> {
    let m = &checked.module;
    for imp in &m.imported_fns {
        let n = &imp.name;
        if m.functions
            .iter()
            .any(|f| f.name == *n || f.locals.iter().any(|v| v.name == *n))
            || m.records.iter().any(|r| r.name == *n)
            || m.sums.iter().any(|r| r.name == *n)
            || m.consts.iter().any(|r| r.name == *n)
        {
            return Err(checked.at_operation(n, format!("shadowed host operation {n}")));
        }
        if used.is_some_and(|names| !names.contains(n)) {
            return Err(format!("unused host operation {n}"));
        }
    }
    Ok(())
}

fn effects(m: &IrModule) -> Result<(), String> {
    let mut parents = vec![vec![]; m.functions.len()];
    let mut pending = vec![];
    for (i, f) in m.functions.iter().enumerate() {
        if !f.certify.is_empty() || !f.ensures.is_empty() || f.facets.fail_sum.is_some() {
            return Err(format!(
                "{}: host builds exclude certify, ensures and fail sums",
                f.name
            ));
        }
        let s = scan_fn_effects_exhaustive(f, m);
        if !s.imp_calls.is_empty() {
            pending.push(i);
        }
        for id in s.local_calls {
            parents[id.0 as usize].push(i);
        }
    }
    let mut visited = vec![false; parents.len()];
    while let Some(i) = pending.pop() {
        if std::mem::replace(&mut visited[i], true) {
            continue;
        }
        let f = &m.functions[i];
        if f.facets.no_gc || f.facets.fuel {
            return Err(format!(
                "{} reaches a host operation and cannot promise no_gc or fuel",
                f.name
            ));
        }
        pending.extend(parents[i].iter().copied());
    }
    Ok(())
}
