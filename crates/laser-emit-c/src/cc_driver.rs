//! Native Clang C11 compilation & linking drivers (`LLP 0020.000 §1.1`).
//! Split out of `emit.rs` to stay cleanly under the 1,500-LOC source cap.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// Compile emitted C11 source to a native `.o` object file using Clang with mandatory Alive2-safe flags.
pub fn compile_c_to_object(
    c_source: &str,
    out_obj: &Path,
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
        "-ffile-prefix-map=/tmp=/laser",
        "-c",
        "-",
        "-o",
    ])
    .arg(out_obj);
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
