//! @ref LLP 0046.022#second-review — keep the provider's ordinary
//! object and publish fresh importer objects only with their bindings.
use crate::{jstr, project};
use laser_emit_c::{EmitOptions, LASER_RT_H, cc_driver, emit::ImportedRecord, try_emit_module};
use laser_sunfish::SunfishCache;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::Instant;

struct Stage(PathBuf);

impl Stage {
    fn create(parent: &Path) -> Result<Self, String> {
        for id in 0..1000 {
            let temp = parent.join(format!(".laser-inline-{}-{id}", std::process::id()));
            match fs::create_dir(&temp) {
                Ok(()) => return Ok(Self(temp)),
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(e) => return Err(io(e)),
            }
        }
        Err("could not allocate a staging directory".into())
    }
}

impl Drop for Stage {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn io(e: std::io::Error) -> String {
    e.to_string()
}

fn write(path: &Path, bytes: &str) -> Result<(), String> {
    fs::File::create_new(path)
        .and_then(|mut f| f.write_all(bytes.as_bytes()))
        .map_err(|e| format!("{}: {e}", path.display()))
}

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
    let dir = dir.ok_or("expected --emit-abi DIR")?;
    let archive = archive.ok_or("use --static-lib DIR/libNAME.a inside a new --emit-abi DIR")?;
    if dir.file_name().is_none()
        || archive.parent() != Some(dir)
        || archive.extension().is_none_or(|ext| ext != "a")
    {
        return Err("expected --static-lib DIR/libNAME.a inside --emit-abi DIR".into());
    }
    if dir.is_symlink() || dir.try_exists().map_err(io)? {
        return Err("imported inlining needs a new --emit-abi directory".into());
    }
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
    let parent = dir
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    fs::create_dir_all(parent).map_err(io)?;
    let parent = fs::canonicalize(parent).map_err(io)?;
    let destination = parent.join(dir.file_name().unwrap());
    let stage = Stage::create(&parent)?;
    let out = stage.0.join("bundle");
    fs::create_dir(&out).map_err(io)?;
    write(&out.join("laser_rt.h"), LASER_RT_H)?;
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
            let path = stage.0.join(format!("{id}.o"));
            cc_driver::compile_staged_object(&source, &path)?;
            objects.push(path);
        }
    }
    let dest = out.join(archive.file_name().unwrap());
    let result = cc_driver::native_archive(&dest)
        .args(&objects)
        .output()
        .map_err(io)?;
    if !result.status.success() || !dest.is_file() {
        return Err(format!(
            "archive failed: {}",
            String::from_utf8_lossy(&result.stderr)
        ));
    }
    publish(&out, &destination).map_err(io)?;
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

// std::fs::rename can replace an empty directory created after validation.
// The native build hosts offer an atomic exclusive directory rename.
#[cfg(any(target_os = "macos", target_os = "linux"))]
fn publish(from: &Path, to: &Path) -> std::io::Result<()> {
    use std::ffi::{CString, c_char, c_int, c_uint};
    use std::os::unix::ffi::OsStrExt;
    let path = |p: &Path| CString::new(p.as_os_str().as_bytes());
    let (a, b) = (path(from)?, path(to)?);
    #[cfg(target_os = "macos")]
    let rc = {
        unsafe extern "C" {
            fn renamex_np(old: *const c_char, new: *const c_char, flags: c_uint) -> c_int;
        }
        const RENAME_EXCL: c_uint = 4;
        // SAFETY: both C strings remain terminated and live for the call.
        unsafe { renamex_np(a.as_ptr(), b.as_ptr(), RENAME_EXCL) }
    };
    #[cfg(target_os = "linux")]
    let rc = {
        unsafe extern "C" {
            fn renameat2(
                olddir: c_int,
                old: *const c_char,
                newdir: c_int,
                new: *const c_char,
                flags: c_uint,
            ) -> c_int;
        }
        const RENAME_NOREPLACE: c_uint = 1;
        const AT_FDCWD: c_int = -100;
        // SAFETY: both C strings remain terminated and live for the call.
        unsafe { renameat2(AT_FDCWD, a.as_ptr(), AT_FDCWD, b.as_ptr(), RENAME_NOREPLACE) }
    };
    if rc == 0 {
        Ok(())
    } else {
        Err(std::io::Error::last_os_error())
    }
}

#[cfg(not(any(target_os = "macos", target_os = "linux")))]
fn publish(from: &Path, to: &Path) -> std::io::Result<()> {
    if to.try_exists()? {
        return Err(std::io::ErrorKind::AlreadyExists.into());
    }
    fs::rename(from, to)
}

#[test]
fn do_not_replace_a_directory_created_during_compilation() {
    let stage = Stage::create(&std::env::temp_dir()).unwrap();
    let src = stage.0.join("bundle");
    let dest = stage.0.join("output");
    fs::create_dir(&src).unwrap();
    fs::create_dir(&dest).unwrap();
    assert!(publish(&src, &dest).is_err());
    assert!(src.is_dir() && dest.is_dir());
}
