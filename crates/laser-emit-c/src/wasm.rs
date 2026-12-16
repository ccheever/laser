//! Freestanding Tier-1 C11 -> `wasm32` compilation helper (`LLP 0019.000 §1.4`, `LLP 0020.000 §1.5`).
//!
//! Routes Laser's existing ISO C11 output (with `#define LASER_FREESTANDING`) through the
//! system Clang (`--target=wasm32 -nostdlib -ffreestanding -Wl,--no-entry`) into a standalone
//! `.wasm` module with ZERO libc/WASI imports (fail-closed: `-Wl,--allow-undefined` is NEVER passed!).
//! Supports generic freestanding options: explicit `--wasm-export <sym>`, generic `--wasm-ld-arg <arg>`,
//! `-Oz` size optimization, optional C ABI shim concatenation, and validated custom sections.
//!
//! @ref LLP 0019.000#14-step-53--detached-1-day-spike-freestanding-tier-1---targetwasm32-proof-point — wasm32 driver
//! @ref LLP 0020.000#15-step-63--conditional-second-consumer-exact3-dual-target-native--wasm32-drawer-target_c_exact_drawer — generic freestanding wasm options

use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

/// Generic freestanding Wasm32 link/build options (`LLP 0020.000 §1.5`).
#[derive(Clone, Debug, Default)]
pub struct WasmBuildOptions {
    /// Explicit Wasm export symbols (`-Wl,--export=<sym>`). When empty, falls back to `-Wl,--export-all`.
    pub exports: Vec<String>,
    /// Generic linker passthrough arguments (`-Wl,<arg>`, e.g. `--initial-memory=...`, `--max-memory=...`).
    pub ld_args: Vec<String>,
    /// Strip debug/name/producer sections (`-Wl,--strip-all`).
    pub strip: bool,
    /// Validated custom sections `(name, payload_bytes)` appended after linking/stripping.
    pub custom_sections: Vec<(String, Vec<u8>)>,
}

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

/// Encode an unsigned integer as WebAssembly ULEB128.
pub fn push_uleb128(out: &mut Vec<u8>, mut val: usize) {
    loop {
        let mut byte = (val & 0x7f) as u8;
        val >>= 7;
        if val != 0 {
            byte |= 0x80;
        }
        out.push(byte);
        if val == 0 {
            break;
        }
    }
}

/// Append a standard WebAssembly custom section (section id = 0) with validated non-empty UTF-8 `name`.
pub fn append_wasm_custom_section(wasm: &mut Vec<u8>, name: &str, payload: &[u8]) -> Result<(), String> {
    if name.is_empty() {
        return Err("wasm custom section name must be non-empty UTF-8".into());
    }
    let name_bytes = name.as_bytes();
    let mut body = Vec::with_capacity(5 + name_bytes.len() + payload.len());
    push_uleb128(&mut body, name_bytes.len());
    body.extend_from_slice(name_bytes);
    body.extend_from_slice(payload);
    wasm.push(0x00); // Custom section ID
    push_uleb128(wasm, body.len());
    wasm.extend_from_slice(&body);
    Ok(())
}

/// Compile freestanding ISO C11 source with default `--export-all` options (zero imports, fail-closed!).
pub fn compile_c_to_wasm32(
    c_source: &str,
    out_wasm: &Path,
    opt_flag: &str,
    strip: bool,
) -> Result<usize, String> {
    compile_c_to_wasm32_with_opts(
        c_source,
        out_wasm,
        opt_flag,
        &WasmBuildOptions {
            strip,
            ..WasmBuildOptions::default()
        },
    )
}

// @ref LLP 0041#exact3-correctness-reports — check the optimized frame
// against the same byte count as the linker. This is a per-frame check,
// not a proof of the maximum simultaneous depth of the call chain.
fn stack_bytes(args: &[String]) -> Result<u32, String> {
    let mut size = None;
    let mut after_z = false;
    for arg in args.iter().flat_map(|arg| arg.split(',')) {
        if matches!(arg, "--no-stack-first" | "-no-stack-first") {
            return Err("wasm32 requires --stack-first to protect static data".into());
        }
        let option = if after_z { Some(arg) } else { arg.strip_prefix("-z") };
        if let Some(raw) = option.and_then(|opt| opt.strip_prefix("stack-size=")) {
            let n = if let Some(hex) = raw.strip_prefix("0x") {
                u32::from_str_radix(hex, 16)
            } else {
                raw.parse::<u32>()
            }.map_err(|_| format!("invalid wasm32 stack size `{raw}`"))?;
            if n == 0 || n % 16 != 0 || size.replace(n).is_some() {
                return Err("specify one positive wasm32 stack size aligned to 16 bytes".into());
            }
        }
        after_z = arg == "-z";
    }
    Ok(size.unwrap_or(65536))
}

/// Compile freestanding ISO C11 source (optionally concatenated with a consumer C ABI shim)
/// into a standalone zero-import `.wasm` module (`LLP 0020.000 §1.5`).
///
/// Fail-closed invariants:
/// - NEVER passes `-Wl,--allow-undefined` (any unresolved extern fails link immediately!).
/// - When `opts.exports` is non-empty, passes `-fvisibility=hidden -ffunction-sections -fdata-sections
///   -Wl,--gc-sections` and explicit `-Wl,--export=<sym>` (so internal helpers and weak
///   `memcpy`/`memset`/`memcmp` are never exported or retained if unused!).
pub fn compile_c_to_wasm32_with_opts(
    c_source: &str,
    out_wasm: &Path,
    opt_flag: &str,
    opts: &WasmBuildOptions,
) -> Result<usize, String> {
    compile_graph_to_wasm32(c_source, &[], out_wasm, opt_flag, opts)
}

// @ref LLP 0041#module-graph-targets — one translation unit per sibling
// keeps private C identifiers local. The entry alone receives the shim.
pub fn compile_graph_to_wasm32(
    c_source: &str,
    dependencies: &[String],
    out_wasm: &Path,
    opt_flag: &str,
    opts: &WasmBuildOptions,
) -> Result<usize, String> {
    compile_graph(c_source, dependencies, out_wasm, opt_flag, opts, false)
}

// @ref LLP 0041.006#rules-for-the-storage-trial — the caller has
// checked the public ABI and kept internal owner helpers private.
pub fn compile_storage_graph_to_wasm32(
    c_source: &str,
    dependencies: &[String],
    out_wasm: &Path,
    opt_flag: &str,
    opts: &WasmBuildOptions,
) -> Result<usize, String> {
    if opts.ld_args.iter().flat_map(|s| s.split(',')).any(|s| {
        matches!(
            s.split('=').next().unwrap_or(""),
            "--shared-memory"
                | "--import-memory"
                | "--export-all"
                | "--export"
                | "--export-if-defined"
        )
    }) || opts
        .exports
        .iter()
        .any(|sym| sym.starts_with("laserrt_") || sym.contains(','))
    {
        return Err("Wasm container storage requires unshared module memory and public function exports. Use --wasm-export for individual functions.".into());
    }
    compile_graph(c_source, dependencies, out_wasm, opt_flag, opts, true)
}

fn compile_graph(
    c_source: &str,
    dependencies: &[String],
    out_wasm: &Path,
    opt_flag: &str,
    opts: &WasmBuildOptions,
    storage: bool,
) -> Result<usize, String> {
    for (name, _) in &opts.custom_sections {
        if name.is_empty() {
            return Err("wasm custom section name must be non-empty".into());
        }
    }
    if let Some(parent) = out_wasm.parent() {
        if !parent.as_os_str().is_empty() {
            let _ = std::fs::create_dir_all(parent);
        }
    }
    let stack = stack_bytes(&opts.ld_args)?;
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
    ]);
    if storage {
        cmd.arg("-DLASER_WASM_STORAGE");
    }
    if opts.exports.is_empty() {
        if storage {
            // --export-all publishes even hidden data symbol addresses.
            cmd.args([
                "-fvisibility=default",
                "-Wl,--export-dynamic,--export-memory,--export=__heap_base",
            ]);
        } else {
            cmd.arg("-Wl,--export-all");
        }
    } else {
        cmd.args([
            "-fvisibility=hidden",
            "-ffunction-sections",
            "-fdata-sections",
            "-Wl,--gc-sections",
        ]);
        for sym in &opts.exports {
            if sym.is_empty() {
                return Err("--wasm-export symbol name must be non-empty".into());
            }
            cmd.arg(format!("-Wl,--export={sym}"));
        }
    }
    for arg in &opts.ld_args {
        cmd.arg(format!("-Wl,{arg}"));
    }
    cmd.arg("-Werror=frame-larger-than")
        .arg(format!("-Wframe-larger-than={stack}"))
        .arg("-Wl,--stack-first")
        .arg(format!("-Wl,-z,stack-size={stack}"));
    if opts.strip {
        cmd.arg("-Wl,--strip-all");
    }
    let dir = Units::new()?;
    cmd.arg("-");
    for (i, text) in dependencies.iter().enumerate() {
        let path = dir.0.join(format!("unit{i}.c"));
        std::fs::write(&path, text).map_err(|e| format!("write {}: {e}", path.display()))?;
        cmd.arg(path);
    }
    // @ref LLP 0043.015.000#link-one-definition — even an optimized
    // sibling may need the wide product. Offer one lazy object after
    // all regular definitions, including any caller-supplied shim.
    let helper = dir.0.join("wide.c");
    std::fs::write(&helper, include_str!("wasm_mul.c.in"))
        .map_err(|e| format!("write {}: {e}", helper.display()))?;
    cmd.arg("-Wl,--fatal-warnings,--start-lib")
        .arg(helper)
        .arg("-Wl,--end-lib")
        .arg("-o")
        .arg(out_wasm);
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
    drop(dir);
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let hint = if stderr.contains("frame-larger-than") {
            "\nReduce local storage or increase the stack with --wasm-ld-arg=-zstack-size=131072 (bytes, 16-byte aligned)."
        } else {
            ""
        };
        return Err(format!("wasm32 clang failed ({}):\n{stderr}{hint}", output.status));
    }
    if !opts.custom_sections.is_empty() {
        let mut wasm_bytes = std::fs::read(out_wasm)
            .map_err(|e| format!("read {}: {e}", out_wasm.display()))?;
        for (name, payload) in &opts.custom_sections {
            append_wasm_custom_section(&mut wasm_bytes, name, payload)?;
        }
        std::fs::write(out_wasm, &wasm_bytes)
            .map_err(|e| format!("write {}: {e}", out_wasm.display()))?;
        return Ok(wasm_bytes.len());
    }
    let bytes = std::fs::metadata(out_wasm)
        .map_err(|e| format!("stat {}: {e}", out_wasm.display()))?
        .len() as usize;
    Ok(bytes)
}

struct Units(std::path::PathBuf);

impl Units {
    fn new() -> Result<Self, String> {
        use std::sync::atomic::{AtomicU64, Ordering};
        static NEXT: AtomicU64 = AtomicU64::new(0);
        loop {
            let n = NEXT.fetch_add(1, Ordering::Relaxed);
            let dir = std::env::temp_dir().join(format!("laser-wasm-{}-{n}", std::process::id()));
            match std::fs::create_dir(&dir) {
                Ok(()) => return Ok(Self(dir)),
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(e) => return Err(format!("create {}: {e}", dir.display())),
            }
        }
    }
}

impl Drop for Units {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
