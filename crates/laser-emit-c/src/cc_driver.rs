//! Native Clang C11 compilation & linking drivers (`LLP 0020.000 §1.1`).
//! Split out of `emit.rs` to stay cleanly under the 1,500-LOC source cap.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// @ref LLP 0041#native-port-repairs — Apple's ar rejects D and reads
/// ZERO_AR_DATE. Keep llvm-ar for ThinLTO on its separate, checked path.
pub fn native_archive(path: &Path) -> Command {
    let mut cmd = Command::new("ar");
    if cfg!(target_os = "macos") {
        cmd.env("ZERO_AR_DATE", "1").arg("rcs");
    } else {
        cmd.arg("rcsD");
    }
    cmd.arg(path);
    cmd
}

/// Compile emitted C11 source to a native `.o` object file using Clang with mandatory Alive2-safe flags.
pub fn compile_c_to_object(
    c_source: &str,
    out_obj: &Path,
    opt_flag: &str,
    sanitize: bool,
) -> Result<(), String> {
    let mut cmd = object_command(opt_flag);
    cmd.args(["-c", "-", "-o"]).arg(out_obj);
    if sanitize {
        cmd.arg("-fsanitize=address,undefined");
        cmd.arg("-fno-sanitize-recover=all");
    }
    compile_object(cmd, c_source)
}

/// Compile a staged C file with its sibling generated runtime header.
/// Use the ordinary object flags. The output does not enter the cache.
pub fn compile_staged_object(source: &Path, object: &Path) -> Result<(), String> {
    let output = object_command("-O3")
        .arg("-c").arg(source).arg("-o").arg(object).output()
        .map_err(|e| format!("failed to spawn clang: {e}"))?;
    if !output.status.success() {
        return Err(format!("clang failed ({}):\n{}", output.status,
            String::from_utf8_lossy(&output.stderr)));
    }
    Ok(())
}

/// @ref LLP 0049.010.003#revision — preserve target and C flags.
/// Use stable source names inside the intermediate modules.
pub fn compile_group_input(source: &Path, bc: &Path) -> Result<(), String> {
    compile_group_input_with_policy(source, bc, false)
}

/// @ref LLP 0049.016.001#revision — this policy influences optimization.
/// The independent object check decides whether a function is call-free.
pub fn compile_group_input_with_policy(source: &Path, bc: &Path, no_builtins: bool) -> Result<(), String> {
    let mut cmd = object_command("-O3");
    if no_builtins {
        cmd.arg("-fno-builtin");
    }
    let result = cmd
        .current_dir(source.parent().ok_or("missing source directory")?)
        .args(["-emit-llvm", "-c"])
        .arg(source.file_name().ok_or("missing group source")?)
        .arg("-o").arg(bc)
        .output().map_err(|e| format!("group clang: {e}"))?;
    if !result.status.success() || !is_bitcode(&std::fs::read(bc).map_err(|e| e.to_string())?) {
        return Err(format!("group clang failed to produce bitcode: {}", String::from_utf8_lossy(&result.stderr)));
    }
    Ok(())
}

/// @ref LLP 0035.002#opt-in-bitcode-archives — pass the same C and required
/// arithmetic and aliasing flags to Clang. No fallback to a native object.
pub fn compile_c_to_thin_lto(c_source: &str, out_obj: &Path) -> Result<(), String> {
    let mut cmd = thin_command();
    cmd.args(["-c", "-", "-o"]).arg(out_obj);
    compile_object(cmd, c_source)?;
    let bytes = std::fs::read(out_obj).map_err(|e| format!("read ThinLTO object: {e}"))?;
    if !is_bitcode(&bytes) {
        return Err("clang did not produce LLVM bitcode with -flto=thin".into());
    }
    Ok(())
}

// Clang can put a platform wrapper before the bitstream (Darwin). This
// rejects a native object. The archiver and consumer still parse the IR.
fn is_bitcode(bytes: &[u8]) -> bool {
    const MAGIC: &[u8] = b"BC\xc0\xde";
    if bytes.starts_with(MAGIC) {
        return true;
    }
    if bytes.len() < 20 || !bytes.starts_with(b"\xde\xc0\x17\x0b") {
        return false;
    }
    let offset = u32::from_le_bytes(bytes[8..12].try_into().unwrap()) as usize;
    let len = u32::from_le_bytes(bytes[12..16].try_into().unwrap()) as usize;
    offset >= 20
        && bytes
            .get(offset..)
            .and_then(|b| b.get(..len))
            .is_some_and(|ir| ir.starts_with(MAGIC))
}

fn thin_command() -> Command {
    let mut cmd = object_command("-O3");
    // Darwin Clang defaults to a larger feature set than a baseline Rust
    // arm64 caller. LLVM then declines even tiny cross-language imports.
    // Restrict only this experimental artifact, never native builds.
    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    cmd.arg("-march=armv8-a");
    cmd.arg("-flto=thin");
    cmd
}

pub fn thin_flags() -> String {
    thin_command()
        .get_args()
        .map(|s| s.to_string_lossy())
        .collect::<Vec<_>>()
        .join(" ")
}

/// Native options requested by the compiler, before the input and output paths.
pub fn native_object_flags(opt_flag: &str) -> String {
    object_command(opt_flag)
        .get_args()
        .map(|s| s.to_string_lossy())
        .collect::<Vec<_>>()
        .join(" ")
}

fn object_command(opt_flag: &str) -> Command {
    let mut cmd = Command::new("clang");
    cmd.args([
        "-x",
        "c",
        "-std=c11",
        opt_flag,
        "-fno-strict-aliasing",
        "-ffp-contract=off",
        "-fno-fast-math",
        "-Wall",
        "-Wextra",
        "-Werror=unknown-attributes",
        "-ffile-prefix-map=/tmp=/laser",
    ]);
    cmd
}

// Clang config files can introduce extra inputs that are invisible in
// preprocessed C, e.g. a profile or plugin at a stable path. Accept only
// the common SDK selector. Its resolved path also appears in the cc1 line.
fn sdk_config(text: &str) -> bool {
    let mut words = text.split_whitespace();
    words.next() == Some("-isysroot")
        && words.next().is_some_and(|s| Path::new(s).is_absolute())
        && words.next().is_none()
}

#[test]
fn bridge_config_rejects_indirect_codegen_inputs() {
    assert!(sdk_config("-isysroot /Library/Developer/SDKs/MacOSX.sdk\n"));
    for config in [
        "-isysroot /sdk\n-fprofile-instr-use=/fixed/default.profdata",
        "-isysroot /sdk -fsanitize-ignorelist=/fixed/ignore",
        "@nested.cfg",
        "-isysroot @path",
    ] {
        assert!(!sdk_config(config));
    }
}

/// @ref LLP 0034.002#mixed-executable-object-reuse — probe the actual
/// object driver and the complete shared include set once per build.
/// Unknown drivers and ambient overrides fall back to ordinary compilation.
pub fn bridge_compile_inputs(opt: &str) -> Option<(PathBuf, Vec<u8>, Vec<u8>)> {
    if !matches!(opt, "-O0" | "-O3")
        || [
            "CPATH",
            "C_INCLUDE_PATH",
            "CCC_OVERRIDE_OPTIONS",
            "GCC_EXEC_PREFIX",
            "COMPILER_PATH",
            "CLANG_CONFIG_FILE_SYSTEM_DIR",
            "CLANG_CONFIG_FILE_USER_DIR",
        ]
        .iter()
        .any(|name| std::env::var_os(name).is_some())
    {
        return None;
    }
    let driver = object_command(opt)
        .args(["-###", "-c", "-", "-o", "laser-unit.o"])
        .output()
        .ok()?;
    let trace = std::str::from_utf8(&driver.stderr).ok()?;
    if !driver.status.success()
        || !trace.contains("clang version")
        || trace.matches("\"-cc1\"").count() != 1
        || !trace.contains("\"-emit-obj\"")
        || !trace.contains("\"-triple\"")
        || [
            "-load",
            "-fpass-plugin",
            "-include",
            "-fmodules",
            "-fprofile",
            "-fsanitize",
            "-fmemory-profile",
        ]
        .iter()
        .any(|flag| trace.contains(&format!("\"{flag}")))
    {
        return None;
    }
    for config in trace
        .lines()
        .filter_map(|l| l.strip_prefix("Configuration file: "))
    {
        if !sdk_config(&std::fs::read_to_string(config).ok()?) {
            return None;
        }
    }
    // A wrapper can change flags for a particular object name without
    // affecting either probe. Only reuse with a direct Clang driver.
    let path = std::env::var_os("PATH")?;
    let command = std::env::split_paths(&path)
        .map(|dir| dir.join("clang"))
        .find(|p| p.is_file())?
        .canonicalize()
        .ok()?;
    let cc1 = trace.lines().find(|line| line.contains("\"-cc1\""))?;
    let executable = cc1.trim_start().strip_prefix('"')?.split_once('"')?.0;
    if Path::new(executable).canonicalize().ok()? != command {
        return None;
    }
    let mut child = object_command(opt)
        .args(["-E", "-dD", "-"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .ok()?;
    let mut input = child.stdin.take()?;
    // The expanded headers can fill stdout while Clang is still reading.
    let output = std::thread::scope(|scope| {
        let writer = std::thread::Builder::new()
            .spawn_scoped(scope, move || input.write_all(crate::LASER_RT_H.as_bytes()));
        let result = child.wait_with_output();
        writer.ok()?.join().ok()?.ok()?;
        result.ok()
    })?;
    (output.status.success() && !output.stdout.is_empty()).then_some((
        command,
        driver.stderr,
        output.stdout,
    ))
}

fn compile_object(mut cmd: Command, c_source: &str) -> Result<(), String> {
    let mut child = cmd
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("failed to spawn clang: {e}"))?;
    if let Some(mut stdin) = child.stdin.take() {
        stdin
            .write_all(c_source.as_bytes())
            .map_err(|e| format!("failed to pipe C to clang: {e}"))?;
    }
    let output = child
        .wait_with_output()
        .map_err(|e| format!("failed waiting for clang: {e}"))?;
    if !output.status.success() {
        return Err(format!(
            "clang failed ({}):\n{}",
            output.status,
            String::from_utf8_lossy(&output.stderr)
        ));
    }
    Ok(())
}

/// Compile emitted C11 + a C test/main driver directly into an executable binary (`lld` when available).
pub fn compile_c_to_executable(
    c_source: &str,
    out_bin: &Path,
    opt_flag: &str,
    sanitize: bool,
) -> Result<(), String> {
    let mut cmd = Command::new("clang");
    cmd.args([
        "-x",
        "c",
        "-std=c11",
        opt_flag,
        "-fno-strict-aliasing",
        "-ffp-contract=off",
        "-fno-fast-math",
        "-Wall",
        "-Wextra",
        "-Werror=unknown-attributes",
        "-fuse-ld=lld",
        "-",
        "-lm",
        "-o",
    ])
    .arg(out_bin);
    if sanitize {
        cmd.arg("-fsanitize=address,undefined");
        cmd.arg("-fno-sanitize-recover=all");
    }
    let mut child = cmd
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("failed to spawn clang: {e}"))?;
    if let Some(mut stdin) = child.stdin.take() {
        stdin
            .write_all(c_source.as_bytes())
            .map_err(|e| format!("failed to pipe C to clang: {e}"))?;
    }
    let output = child
        .wait_with_output()
        .map_err(|e| format!("failed waiting for clang: {e}"))?;
    if !output.status.success() {
        return Err(format!(
            "clang link failed ({}):\n{}",
            output.status,
            String::from_utf8_lossy(&output.stderr)
        ));
    }
    Ok(())
}

/// Link multiple compiled `.o` object files together with a C test/main driver into an executable.
pub fn link_objects_with_c_driver(
    objects: &[PathBuf],
    driver_c: &str,
    out_bin: &Path,
    opt_flag: &str,
    sanitize: bool,
) -> Result<(), String> {
    let mut cmd = Command::new("clang");
    cmd.args([
        "-std=c11",
        opt_flag,
        "-fno-strict-aliasing",
        "-ffp-contract=off",
        "-fno-fast-math",
        "-Wall",
        "-Wextra",
        "-Werror=unknown-attributes",
        "-fuse-ld=lld",
    ]);
    for obj in objects {
        cmd.arg(obj);
    }
    cmd.args(["-x", "c", "-", "-lm", "-o"]).arg(out_bin);
    if sanitize {
        cmd.arg("-fsanitize=address,undefined");
        cmd.arg("-fno-sanitize-recover=all");
    }
    let mut child = cmd
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("failed to spawn clang: {e}"))?;
    if let Some(mut stdin) = child.stdin.take() {
        stdin
            .write_all(driver_c.as_bytes())
            .map_err(|e| format!("failed to pipe driver C to clang: {e}"))?;
    }
    let output = child
        .wait_with_output()
        .map_err(|e| format!("failed waiting for clang: {e}"))?;
    if !output.status.success() {
        return Err(format!(
            "clang multi-module link failed ({}):\n{}",
            output.status,
            String::from_utf8_lossy(&output.stderr)
        ));
    }
    Ok(())
}

#[test]
fn bitcode_probe_accepts_raw_and_bounded_wrapped_objects() {
    let raw = b"BC\xc0\xde";
    assert!(is_bitcode(raw));
    assert!(!is_bitcode(b"\xcf\xfa\xed\xfe"));
    let mut obj = [0; 24];
    obj[..4].copy_from_slice(b"\xde\xc0\x17\x0b");
    obj[8..12].copy_from_slice(&20u32.to_le_bytes());
    obj[12..16].copy_from_slice(&4u32.to_le_bytes());
    obj[20..].copy_from_slice(raw);
    assert!(is_bitcode(&obj));
    for n in 0..obj.len() {
        assert!(!is_bitcode(&obj[..n]));
    }
    for field in [8, 12] {
        let mut invalid = obj;
        invalid[field..field + 4].fill(0xff);
        assert!(!is_bitcode(&invalid));
    }
    obj[20] = 0;
    assert!(!is_bitcode(&obj));
}
