//! @ref LLP 0046.022#second-review — keep the provider's ordinary
//! object and publish fresh importer objects only with their bindings.
use crate::native_bundle::{Bundle, write};
use crate::{jstr, project};
use laser_emit_c::{EmitOptions, cc_driver, emit::ImportedRecord, try_emit_module};
use laser_sunfish::SunfishCache;
use std::path::Path;
use std::time::Instant;

#[allow(clippy::too_many_arguments)]
pub(crate) fn build(
    path: &Path,
    name: &str,
    prefix: &str,
    lean: &Path,
    dir: Option<&Path>,
    archive: Option<&Path>,
    force: bool,
    json: bool,
) -> Result<(), String> {
    let start = Instant::now();
    let stage = Bundle::new(dir, archive)?;
    let (mut program, roots) = project::load(path, None, false)?;
    if program.has_errors() {
        let mut errors: Vec<_> = program
            .diagnostics
            .iter()
            .map(|d| format!("[{}] {}", d.code, d.message))
            .collect();
        for module in &program.modules {
            for d in &module.diagnostics {
                errors.push(project::diagnostic(&program, &module.name, d));
            }
        }
        return Err(errors.join("\n"));
    }
    let deferred = ImportedRecord::select(&program, name)?.modules();
    let cache = SunfishCache::open_default()?;
    let verified =
        cache.build_k_with_deferred_objects(&mut program, lean, prefix, force, &deferred)?;
    // Replay changes check decisions. Never emit from a pre-replay snapshot.
    let plan = ImportedRecord::select(&program, name)?;
    if plan.modules() != deferred || verified.len() != program.modules.len() {
        return Err("inconsistent caller selection after replay".into());
    }
    let out = &stage.out;
    let mut objects = vec![];
    let (mut hits, mut approved, mut total, mut emitted, mut elided) = (0, 0u64, 0u64, 0u64, 0u64);
    let (mut copied, mut deleted, mut bytes, mut rom) = (0u64, 0u64, 0, 0);
    for (m, (object, mask)) in program.modules.iter().zip(verified) {
        let id = &m.name;
        let source = out.join(format!("{id}.c"));
        approved += u64::from(mask.approved_sites);
        total += u64::from(mask.total_sites);
        if deferred.contains(id) != object.is_none() {
            return Err(format!("wrong object policy for {id}"));
        }
        let bundle = if let Some(art) = &object {
            if !art.certify_ok || art.module_name != *id {
                return Err(format!("missing verified object for {id}"));
            }
            hits += usize::from(art.cache_hit);
            try_emit_module(
                m,
                EmitOptions {
                    force_all_checks: force,
                    external_rt_h: true,
                    symbol_prefix: prefix.into(),
                    ..Default::default()
                },
            )?
        } else {
            let (bundle, cost) = plan.emit(id, prefix, force)?;
            copied += u64::from(cost.checks_emitted);
            deleted += u64::from(cost.checks_elided);
            bytes += cost.bytes;
            rom += cost.rom_bytes;
            bundle
        };
        emitted += u64::from(bundle.checks_emitted);
        elided += u64::from(bundle.checks_elided);
        let banner = format!(
            "// Laser K {id}, Lean {}/{}, --inline-record {} from {}, force_all_checks={force}\n",
            mask.approved_sites,
            mask.total_sites,
            name,
            plan.provider()
        );
        write(&source, &format!("{banner}{}", bundle.c_source))?;
        write(
            &out.join(format!("{id}.h")),
            &format!("{banner}{}", bundle.c_header),
        )?;
        write(
            &out.join(format!("{id}.rs")),
            &format!("{banner}{}", bundle.rust_ffi),
        )?;
        if let Some(art) = object {
            objects.push(art.obj_path);
        } else {
            let path = stage.temp(&format!("{id}.o"));
            cc_driver::compile_staged_object(&source, &path)?;
            objects.push(path);
        }
    }
    stage.pack(&objects)?;
    stage.publish()?;
    let elapsed = start.elapsed().as_secs_f64() * 1000.0;
    let callers = plan
        .call_counts()
        .map(|(m, n)| format!("{}:{n}", jstr(m)))
        .collect::<Vec<_>>()
        .join(",");
    if json {
        println!(
            concat!(
                "{{\"ok\":true{},\"modules\":{},\"cache_hits\":{},\"elapsed_ms\":{:.3},",
                "\"verification_mode\":\"lean4\",\"lean_approved\":{},\"lean_total\":{},",
                "\"checks_emitted\":{},\"checks_elided\":{},\"force_all_checks\":{},",
                "\"trusted_inline_record_hints\":[{}],\"provider\":{},\"imported_calls\":{{{}}},",
                "\"copied_checks_emitted\":{},\"copied_checks_elided\":{},",
                "\"copied_c_bytes\":{},\"copied_rom_bytes\":{},\"linked_verified\":false}}"
            ),
            roots,
            objects.len(),
            hits,
            elapsed,
            approved,
            total,
            emitted,
            elided,
            force,
            jstr(name),
            jstr(plan.provider()),
            callers,
            copied,
            deleted,
            bytes,
            rom
        );
    } else {
        println!(
            "requested inlining of {}.{name} in {callers}. Lean {approved}/{total}, copied checks emitted {copied}, elided {deleted}. Inspect the linked caller.",
            plan.provider()
        );
    }
    Ok(())
}
