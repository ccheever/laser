//! @ref LLP 0041#module-graph-targets — reuse native project discovery and
//! proof replay. No host object or library is an input to the Wasm link.
use crate::project;
use laser_ir::IrModule;
use laser_sunfish::SunfishCache;
use std::path::Path;

pub(super) struct Providers {
    pub modules: Vec<IrModule>,
    pub lean: Option<(u64, u64)>,
}

pub(super) fn prepare(
    path: &Path,
    std: Option<&Path>,
    cache: &SunfishCache,
    lean: Option<&Path>,
) -> Result<(IrModule, Providers), String> {
    let (mut p, _) = project::load(path, std, false)?;
    if p.has_errors() {
        let mut errors: Vec<_> = p
            .diagnostics
            .iter()
            .map(|d| format!("[{}] {}", d.code, d.message))
            .collect();
        for m in &p.modules {
            errors.extend(
                m.diagnostics
                    .iter()
                    .map(|d| project::diagnostic(&p, &m.name, d)),
            );
        }
        return Err(errors.join("\n"));
    }
    // Ordinary graph replay uses portable witnesses. A future target-sized
    // graph must bind every verdict to width and dependency hashes first.
    if p.modules.iter().any(|m| m.pointer_width.is_some()) {
        return Err("target-sized integers require a standalone module".into());
    }
    let lean = if let Some(bin) = lean {
        let masks = cache.check_program_lean(&mut p, bin)?;
        Some(masks.iter().fold((0, 0), |(pass, total), m| {
            (
                pass + u64::from(m.approved_sites),
                total + u64::from(m.total_sites),
            )
        }))
    } else {
        for m in &mut p.modules {
            if !laser_verify::verify_module(m).certify_ok {
                return Err(format!("{} failed the wasm32 Tier-1 certify gate", m.name));
            }
        }
        None
    };
    let stem = path.file_stem().and_then(|v| v.to_str());
    let index = p
        .modules
        .iter()
        .position(|m| Some(m.name.as_str()) == stem)
        .ok_or_else(|| format!("no entry for {}", path.display()))?;
    let entry = p.modules.remove(index);
    Ok((
        entry,
        Providers {
            modules: p.modules,
            lean,
        },
    ))
}

// @ref LLP 0041.006#rules-for-the-storage-trial — keep lifetimes
// inside one Wasm invocation. Handles can hide inside Copy aggregates.
pub(super) struct Storage {
    pub needed: bool,
    pub host_functions: Option<Vec<String>>,
}

pub(super) fn storage(
    m: &IrModule,
    providers: Option<&Providers>,
    prefix: &str,
) -> Result<Storage, String> {
    use laser_ir::Ty;
    use std::collections::HashSet;
    fn owns_or_names_storage(ty: Ty) -> bool {
        matches!(
            ty,
            Ty::Arena(_) | Ty::ArenaScalar(_) | Ty::ArenaHandle(_) | Ty::Pool(_) | Ty::Handle(_)
        )
    }
    // Once a type passes, its whole subtree can be skipped at every
    // subsequent export of this module. The first violation stops the build.
    fn internal(m: &IrModule, ty: Ty, seen: &mut HashSet<Ty>) -> bool {
        if owns_or_names_storage(ty) {
            return true;
        }
        match ty {
            Ty::Record(r) | Ty::View { target: r, .. } | Ty::RowEdit(r) | Ty::SlabView(r) => {
                seen.insert(Ty::Record(r))
                    && m.record(r)
                        .fields
                        .iter()
                        .any(|field| internal(m, field.ty, seen))
            }
            Ty::Sum(id) => {
                seen.insert(ty)
                    && m.sum(id)
                        .variants
                        .iter()
                        .any(|v| v.fields.iter().any(|(_, t)| internal(m, *t, seen)))
            }
            _ => false,
        }
    }
    // @ref LLP 0043.021#internal-calls-and-host-names — a public
    // name needed for linkage need not be a host entry point.
    let modules = || std::iter::once(m).chain(providers.into_iter().flat_map(|p| &p.modules));
    let mut uses_storage = false;
    let mut borrowed = HashSet::new();
    for module in modules() {
        let needs = module.functions.iter().any(|f| {
            owns_or_names_storage(f.ret_ty) || f.locals.iter().any(|l| owns_or_names_storage(l.ty))
        }) || module
            .records
            .iter()
            .flat_map(|r| &r.fields)
            .any(|field| owns_or_names_storage(field.ty))
            || module
                .sums
                .iter()
                .flat_map(|s| &s.variants)
                .flat_map(|v| &v.fields)
                .any(|(_, t)| owns_or_names_storage(*t));
        if !needs {
            continue;
        }
        uses_storage = true;
        let mut interface = None;
        let mut seen = HashSet::new();
        for f in module.functions.iter().filter(|f| f.export_abi) {
            let mut loan = false;
            let forbidden = internal(module, f.ret_ty, &mut seen) || f.params.iter().any(|id| {
                let p = &f.locals[id.0 as usize];
                if matches!(p.ty, Ty::Arena(_) | Ty::ArenaScalar(_))
                    && m.closed_calls && module.closed_calls && module.name != m.name && f.is_pub
                    && matches!(p.mode, laser_syntax::ParamMode::In | laser_syntax::ParamMode::InOut)
                {
                    loan = true;
                    return matches!(p.ty, Ty::Arena(r) if internal(module, Ty::Record(r), &mut seen));
                }
                internal(module, p.ty, &mut seen)
            });
            if forbidden
                || (loan
                    && !interface
                        .get_or_insert_with(|| laser_ir::native_k_interface(module))
                        .functions
                        .contains_key(&f.name))
            {
                return Err(format!(
                    "{}.{}: Wasm Arena, Pool and Handle values must stay inside a call. Export a function that operates on caller slices.",
                    module.name, f.name
                ));
            }
            if loan {
                borrowed.insert((&module.name, &f.name));
            }
        }
    }
    let host_functions = if borrowed.is_empty() {
        None
    } else {
        let names: Vec<_> = modules()
            .flat_map(|module| module.functions.iter().map(move |f| (&module.name, f)))
            .filter(|(module, f)| f.export_abi && !borrowed.contains(&(*module, &f.name)))
            .map(|(_, f)| format!("{prefix}{}", f.name))
            .collect();
        if names.is_empty() {
            return Err("Wasm needs a public function without arena parameters".into());
        }
        Some(names)
    };
    Ok(Storage {
        needed: uses_storage,
        host_functions,
    })
}
