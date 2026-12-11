//! Freestanding Tier-1 C11 -> `wasm32` compilation helper (`LLP 0019.000 §1.4`).
//!
//! Routes Laser's existing ISO C11 output (with `#define LASER_FREESTANDING`) through the
//! system Clang (`--target=wasm32 -nostdlib -ffreestanding -Wl,--no-entry -Wl,--export-all`)
//! into a standalone `.wasm` module with zero libc/WASI imports! No custom Wasm backend.
//!
//! @ref LLP 0019.000#14-step-53--detached-1-day-spike-freestanding-tier-1---targetwasm32-proof-point — wasm32 driver

use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

/// Locate a Clang binary with freestanding `wasm32` headers (`LASER_WASM_CC`, `/usr/bin/clang`, or `clang`).
pub fn find_wasm_clang() -> String {
    if let Ok(cc) = std::env::var("LASER_WASM_CC") {
        return cc;
    }
    if Path::new("/usr/bin/clang").is_file() {
        return "/usr/bin/clang".to_string();
    }
    "clang".to_string()
}

/// Compile freestanding ISO C11 source (optionally concatenated with a thin scalar-pair
/// `(ptr, len)` wasm-export C harness) into a standalone stripped `.wasm` module!
pub fn compile_c_to_wasm32(
    c_source: &str,
    out_wasm: &Path,
    opt_flag: &str,
    strip: bool,
) -> Result<usize, String> {
    if let Some(parent) = out_wasm.parent() {
        if !parent.as_os_str().is_empty() {
            let _ = std::fs::create_dir_all(parent);
        }
    }
    let cc = find_wasm_clang();
    let mut cmd = Command::new(&cc);
    cmd.args([
        "--target=wasm32",
        "-x",
        "c",
        "-std=c11",
        "-nostdlib",
        "-ffreestanding",
        opt_flag,
        "-fno-strict-aliasing",
        "-ffp-contract=off",
        "-fno-fast-math",
        "-DLASER_FREESTANDING",
        "-Wall",
        "-Wextra",
        "-Wno-unused-function",
        "-Wno-unused-parameter",
        "-Wl,--no-entry",
        "-Wl,--export-all",
        "-Wl,--allow-undefined",
    ]);
    if strip {
        cmd.arg("-Wl,--strip-all");
    }
    cmd.args(["-", "-o"]).arg(out_wasm);
    let mut child = cmd
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("failed to spawn `{cc}` for wasm32: {e}"))?;
    if let Some(mut stdin) = child.stdin.take() {
        stdin
            .write_all(c_source.as_bytes())
            .map_err(|e| format!("failed piping C11 to `{cc}`: {e}"))?;
    }
    let output = child
        .wait_with_output()
        .map_err(|e| format!("failed waiting for `{cc}`: {e}"))?;
    if !output.status.success() {
        return Err(format!(
            "wasm32 clang failed ({}):\n{}",
            output.status,
            String::from_utf8_lossy(&output.stderr)
        ));
    }
    let bytes = std::fs::metadata(out_wasm)
        .map_err(|e| format!("stat {}: {e}", out_wasm.display()))?
        .len() as usize;
    Ok(bytes)
}
