//! @ref LLP 0044.002#evidence-from-one-build — inspect the native object selected by
//! this build. No second compile and no inference about the linked product.
use crate::{jstr, target::Target};
use laser_sunfish::{BuildArtifact, blake3_hex};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const FLAG: &str = "--emit-object-listing";

fn destination(path: &Path) -> Result<PathBuf, String> {
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let name = path.file_name().ok_or("expected an output name")?;
    let dir = parent
        .canonicalize()
        .map_err(|e| format!("{}: {e}", parent.display()))?;
    Ok(dir.join(name))
}

// Deliberately bounded grammar. Never report an option as effective on a
// route which ignores it, or treat a second positional as a destination.
pub(super) fn parse(
    args: &[String],
    input: &str,
    target: Target,
) -> Result<Option<PathBuf>, String> {
    if !args.iter().any(|s| s.starts_with(FLAG)) {
        return Ok(None);
    }
    if !args.iter().any(|s| s == "--release")
        || !input.ends_with(".lsrk")
        || !Path::new(input).is_file()
        || target == Target::Wasm32
    {
        return Err("requires a standalone .lsrk native --release build".into());
    }
    let mut dir = None;
    let mut source = false;
    let mut outputs = vec![destination(Path::new(input))?];
    let mut seen = std::collections::HashSet::new();
    let mut it = args.iter().map(String::as_str);
    while let Some(arg) = it.next() {
        if !seen.insert(arg) {
            return Err(format!("repeated argument {arg}"));
        }
        match arg {
            "--release" | "--tier1-only" | "--lean" | "--json" | "--target=native64"
            | "--target=native32" => {}
            "--target" => {
                it.next().ok_or("missing target")?;
            }
            FLAG | "--static-lib" | "--emit-abi" => {
                let value = it
                    .next()
                    .filter(|s| !s.is_empty() && !s.starts_with('-'))
                    .ok_or_else(|| format!("missing path for {arg}"))?;
                let path = Path::new(value);
                if arg == FLAG {
                    if path.symlink_metadata().is_ok() {
                        return Err("use a fresh listing directory".into());
                    }
                    dir = Some(destination(path)?);
                } else if arg == "--emit-abi" && path.is_dir() {
                    // Existing directory receives files. It can contain the new directory.
                    let name = Path::new(input).file_stem().unwrap().to_string_lossy();
                    for f in [
                        "laser_rt.h".to_string(),
                        format!("{name}.h"),
                        format!("{name}.c"),
                        format!("{name}.rs"),
                    ] {
                        outputs.push(destination(&path.join(f))?);
                    }
                } else {
                    outputs.push(destination(path)?);
                }
            }
            s if s == input && !source => source = true,
            _ => return Err(format!("unsupported argument {arg}")),
        }
    }
    let dir = dir.ok_or("expected a new directory")?;
    outputs.push(dir.clone());
    outputs.sort();
    if !source || outputs.windows(2).any(|pair| pair[0] == pair[1]) {
        return Err("expected separate input and output destinations".into());
    }
    Ok(Some(dir))
}

fn objdump(dir: &Path, args: &[&str]) -> Result<String, String> {
    let result = Command::new("llvm-objdump")
        .current_dir(dir)
        .args(args)
        .output()
        .map_err(|e| format!("cannot run llvm-objdump: {e}"))?;
    if !result.status.success() || !result.stderr.is_empty() {
        return Err(format!(
            "llvm-objdump ({}): {}",
            result.status,
            String::from_utf8_lossy(&result.stderr)
        ));
    }
    String::from_utf8(result.stdout).map_err(|_| "invalid llvm-objdump output".into())
}

pub(super) fn emit(
    dir: &Path,
    art: &BuildArtifact,
    source: &str,
    compiler: &str,
    target: Target,
    mode: &str,
    opt: &str,
) -> Result<(), String> {
    let io = |e: std::io::Error| format!("{}: {e}", dir.display());
    let object = fs::read(&art.obj_path).map_err(io)?;
    if blake3_hex(&object) != art.obj_hash {
        return Err("native object differs from build digest".into());
    }
    fs::create_dir(dir).map_err(io)?;
    let version = objdump(dir, &["--version"])?;
    fs::write(dir.join("module.o"), object).map_err(io)?;
    let listing = objdump(dir, &["--syms", "--reloc", "--disassemble", "module.o"])?;
    if version.trim().is_empty()
        || !listing.contains("SYMBOL TABLE:")
        || !listing.contains("Disassembly of section ")
    {
        return Err("llvm-objdump did not produce a symbol table and disassembly".into());
    }
    fs::write(dir.join("listing.txt"), &listing).map_err(io)?;
    let target = if target == Target::Portable {
        "default".to_owned()
    } else {
        format!("native{}", usize::BITS)
    };
    let report = format!(
        concat!(
            "{{\"stage\":\"native-object-before-link\",\"module\":{},\"source_blake3\":{},",
            "\"target\":{},\"host_arch\":{},\"host_os\":{},\"compiler_key\":{},",
            "\"body\":\"portable\",\"source_verification_mode\":{},\"clang_options\":{},",
            "\"lsri_hash\":{},\"ir_hash\":{},\"object_blake3\":{},\"listing_blake3\":{},",
            "\"tool\":\"llvm-objdump\",\"tool_version\":{},",
            "\"limits\":\"External destinations and inline origins unresolved. No machine proof or resource bound.\"}}\n"
        ),
        jstr(&art.module_name),
        jstr(&blake3_hex(source.as_bytes())),
        jstr(&target),
        jstr(std::env::consts::ARCH),
        jstr(std::env::consts::OS),
        jstr(compiler),
        jstr(mode),
        jstr(&laser_emit_c::cc_driver::native_object_flags(opt)),
        jstr(&art.lsri_hash),
        jstr(&art.ir_hash),
        jstr(&art.obj_hash),
        jstr(&blake3_hex(listing.as_bytes())),
        jstr(
            version
                .lines()
                .find(|s| s.contains("version"))
                .unwrap_or(version.trim())
                .trim()
        )
    );
    // The manifest is the completion marker. Failed output is never reusable.
    let tmp = dir.join("report.tmp");
    fs::write(&tmp, report).map_err(io)?;
    fs::rename(tmp, dir.join("report.json")).map_err(io)?;
    Ok(())
}
