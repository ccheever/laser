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
