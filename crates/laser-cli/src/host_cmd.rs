//! @ref LLP 0043.034.000#routes-and-tests — standalone invocation.
//! No ordinary object cache entry or script provider can bind these calls.
use crate::{Target, jstr};
use laser_emit_c::{cc_driver::native_archive, compile_c_to_object, wasm};
use std::{collections::BTreeSet, fs, path::Path};
mod binding;
mod check;
pub(crate) use check::reserved;
use binding::HostUnit;

pub(super) fn command(args: &[String], target: Target, check: Option<&str>) -> i32 {
    let json = args.iter().any(|a| a == "--json");
    match run(args, target, check) {
        Ok((file, unit)) => {
            if json {
                println!(
                    r#"{{"ok":true,"file":{},"verification_mode":"runtime","host":{}}}"#,
                    jstr(file),
                    unit.schema()
                );
            } else {
                let action = if check.is_some() { "checked" } else { "built" };
                println!("{action} {file} (host operations, runtime checks only)");
            }
            0
        }
        Err(e) => {
            if json {
                println!(
                    r#"{{"ok":false,"diagnostics":[{{"code":"host","severity":"Error","message":{}}}]}}"#,
                    jstr(&e)
                );
            }
            eprintln!("host operation: {e}");
            1
        }
    }
}

fn run<'a>(
    args: &'a [String],
    target: Target,
    check: Option<&str>,
) -> Result<(&'a str, HostUnit), String> {
    let build = check.is_none();
    let wasm = target == Target::Wasm32;
    let mut seen = BTreeSet::new();
    let mut it = args.iter();
    let mut file = None;
    let mut abi = None;
    let mut out = None;
    let mut archive = None;
    let mut opt = "-O0";
    while let Some(a) = it.next() {
        let mut value = || {
            it.next()
                .filter(|s| !s.is_empty() && !s.starts_with('-'))
                .ok_or_else(|| format!("missing value for {a}"))
        };
        let key = match a.as_str() {
            "--json" => "json",
            "--host" if build => "host",
            "--target" => {
                value()?;
                "target"
            }
            s if s.starts_with("--target=") => "target",
            "--dev" if build => "mode",
            "--release" if build => {
                opt = "-O3";
                "mode"
            }
            "--force-all-checks" if build => "checks",
            "--emit-abi" if build && !wasm => {
                abi = Some(Path::new(value()?));
                "abi"
            }
            "--static-lib" if build && !wasm => {
                archive = Some(Path::new(value()?));
                "archive"
            }
            "-o" | "--out" if build && wasm => {
                out = Some(Path::new(value()?));
                "out"
            }
            s if !s.starts_with('-') && s.ends_with(".lsrk") => {
                file = Some(s);
                "file"
            }
            _ => {
                return Err(format!(
                    "unsupported host argument {a}. Use a standalone K file with runtime checks only"
                ));
            }
        };
        if !seen.insert(key) {
            return Err(format!("duplicate or conflicting host option {a}"));
        }
    }
    let file = file.ok_or("expected a standalone .lsrk file")?;
    let name = Path::new(file)
        .file_stem()
        .and_then(|s| s.to_str())
        .filter(|s| crate::owner_cmd::targets::owner_stem(s))
        .ok_or("invalid host module stem")?;
    let input;
    let source = match check {
        Some(s) => s,
        None => {
            input = fs::read_to_string(file).map_err(io)?;
            &input
        }
    };
    let unit = HostUnit::new(Path::new(file), name, source, target)?;
    if !build {
        // Check the same parameter lowering without staging any outputs.
        unit.emit()?;
        return Ok((file, unit));
    }
    if !seen.contains("host") {
        return Err("use build --host".into());
    }
    if archive.is_some_and(|p| !ext(p, "a")) {
        return Err("expected a .a archive".into());
    }
    let dir = if wasm {
        parent(out.filter(|p| ext(p, "wasm")).ok_or("use -o FILE.wasm")?)
    } else {
        abi.ok_or("use --emit-abi DIR")?
    };
    let code = unit.emit()?;
    stage(dir, |scratch| {
        if let Some(out) = out {
            let path = scratch.join("host.wasm");
            let opts = laser_emit_c::WasmBuildOptions {
                exports: unit.exports(),
                ld_args: vec![],
                strip: true,
                custom_sections: vec![("laser.host".into(), unit.schema().into_bytes())],
            };
            wasm::compile_storage_graph_to_wasm32(&code.c, &[], &path, opt, &opts)?;
            return fs::rename(path, out).map_err(io);
        }
        let obj = scratch.join("host.o");
        compile_c_to_object(&code.c, &obj, opt, false)?;
        for (ext, body) in [("c", code.c), ("rs", code.rust)] {
            fs::write(scratch.join(format!("{name}.{ext}")), body).map_err(io)?;
        }
        let mut files = ["c", "rs"]
            .map(|ext| {
                let filename = format!("{name}.{ext}");
                (scratch.join(&filename), dir.join(&filename))
            })
            .to_vec();
        if let Some(path) = archive {
            let archive_dir = parent(path);
            stage(archive_dir, |temp| {
                let built = temp.join("host.a");
                let output = native_archive(&built).arg(&obj).output().map_err(io)?;
                if !output.status.success() {
                    return Err(String::from_utf8_lossy(&output.stderr).into_owned());
                }
                files.push((built, path.to_owned()));
                publish(&files)
            })
        } else {
            publish(&files)
        }
    })?;
    Ok((file, unit))
}
fn ext(p: &Path, want: &str) -> bool {
    p.extension().is_some_and(|x| x == want)
}
fn parent(p: &Path) -> &Path {
    p.parent()
        .filter(|d| !d.as_os_str().is_empty())
        .unwrap_or(Path::new("."))
}
fn io(e: std::io::Error) -> String {
    e.to_string()
}
fn stage(dir: &Path, write: impl FnOnce(&Path) -> Result<(), String>) -> Result<(), String> {
    fs::create_dir_all(dir).map_err(io)?;
    use std::sync::atomic::{AtomicU64, Ordering};
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let scratch = loop {
        let n = NEXT.fetch_add(1, Ordering::Relaxed);
        let path = dir.join(format!(".laser-host-{}-{n}", std::process::id()));
        match fs::create_dir(&path) {
            Ok(()) => break path,
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(io(e)),
        }
    };
    let result = write(&scratch);
    if result.is_ok() || !scratch.join("prior").exists() {
        let _ = fs::remove_dir_all(scratch);
    }
    result
}

// @ref LLP 0043.034.001#publication — publish the archive last.
// A later rename can fail even after all files compiled successfully.
// Restore the earlier bindings in reverse order in that case.
fn publish(files: &[(std::path::PathBuf, std::path::PathBuf)]) -> Result<(), String> {
    let Some(((new, dest), rest)) = files.split_first() else {
        return Ok(());
    };
    if rest.is_empty() {
        return fs::rename(new, dest).map_err(io);
    }
    let prior = parent(new).join("prior");
    let backup = prior.join(dest.file_name().unwrap());
    let had_old = match fs::symlink_metadata(dest) {
        Ok(m) if m.is_file() => {
            fs::create_dir_all(&prior).map_err(io)?;
            fs::copy(dest, &backup).map_err(io)?;
            true
        }
        Ok(_) => {
            return Err(format!(
                "expected a regular output file at {}",
                dest.display()
            ));
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => false,
        Err(e) => return Err(io(e)),
    };
    if let Err(e) = fs::rename(new, dest) {
        let _ = fs::remove_file(&backup);
        let _ = fs::remove_dir(&prior);
        return Err(io(e));
    }
    if let Err(failure) = publish(rest) {
        let rollback = if had_old {
            fs::rename(&backup, dest)
        } else {
            fs::remove_file(dest)
        };
        if let Err(err) = rollback {
            return Err(format!(
                "{failure}. Could not restore {}: {err}. Inspect {}",
                dest.display(),
                prior.display()
            ));
        }
        let _ = fs::remove_dir(&prior);
        return Err(failure);
    }
    Ok(())
}
