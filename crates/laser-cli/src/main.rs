//! `laser` CLI — Agent-Oracle compiler frontend for Laser v2 (`LLP 0011.000 §5, §8`).
//!
//! Subcommands (all supporting `--json` structured agent output with zero fail-fast):
//! - `laser check <file.lsr> [--json]`
//! - `laser verify <file.lsr> [--explain] [--json]`
//! - `laser build <file.lsr> [--dev|--release] [--emit-abi <dir>] [--json]`
//! - `laser test <file.lsr> [--json]` (3-arm differential parity + PBT falsification!)
//! - `laser fmt <file.lsr> [--check] [--stdout]`
//! - `laser query facts <file.lsr|file.lsrk>:<line>`
//! - `laser query layout <file.lsr> <Type>`
//! - `laser query checks <file.lsr|file.lsrk> <fn|Owner.method>`
//! - `laser spec-lock <file.lsr> [--json]`
//! - `laser audit <file.lsr> [--json]`
//!
//! @ref LLP 0011#4-verification-explicit-tcb-ledger--agent-native-tooling — CLI

mod bridge;
mod project;
mod build_cmd;
mod owner_cmd;
mod feedback;
mod thin_lto;
mod target;
use target::Target;
#[cfg(test)]
mod compact_tests;
mod verify_cmd;
mod effects;

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{self, Command};
use std::time::Instant;

use laser_emit_c::{
    compile_c_to_executable, compile_c_to_object, emit_module, link_objects_with_c_driver,
    EmitOptions,
};
use laser_ir::*;
use laser_pilot::{ExecOutcome, PilotState, Val};
use laser_syntax::format_source;
use laser_verify::{audit_spec_vacuity, verify_module};

// @ref LLP 0041.005#closed-calls — the target and origin map are
// independent. Even a Wasm build without a map must resolve every K call.
fn elaborate_input(path: &str, name: &str, src: &str, target: Target) -> IrModule {
    if path.ends_with(".lsrk") {
        elaborate_k(name, src, &[], target.width()).0
    } else {
        elaborate_for_width(name, src, target.width())
    }
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() || matches!(args[0].as_str(), "-h" | "--help" | "help") {
        print_help();
        return;
    }
    // @ref LLP 0043#compiler-identity-during-the-port — the caller's
    // checkout can be different or have no Git metadata at all.
    if args[0] == "--version" {
        if args.len() != 1 {
            eprintln!("laser --version takes no arguments");
            process::exit(2);
        }
        println!(
            "laser {} git={} source={}",
            env!("CARGO_PKG_VERSION"),
            env!("LASER_BUILD_REVISION"),
            laser_sunfish::COMPILER_SRC_FINGERPRINT,
        );
        return;
    }
    let mut options = &args[1..];
    if args[0] == "run" && let Some(end) = options.iter().position(|v| v == "--") {
        options = &options[..end];
    }
    if options.iter().any(|s| s.starts_with("--emit-object-listing"))
        && (args[0] != "build" || options.iter().any(|s| s == "--exe" || s.starts_with("--exe=")))
    {
        eprintln!("--emit-object-listing applies to laser build only");
        process::exit(2);
    }
    if args[0] != "test"
        && options
            .iter()
            .any(|s| s == "--pilot-fuel" || s.starts_with("--pilot-fuel="))
    {
        eprintln!("--pilot-fuel applies to laser test only");
        process::exit(2);
    }
    let target = Target::parse(&args[0], options).unwrap_or_else(|e| {
        eprintln!("{e}");
        process::exit(2)
    });
    if options.iter().any(|s| s.starts_with("--k-modules"))
        && (!matches!(args[0].as_str(), "check" | "build")
            || options.iter().filter(|s| *s == "--k-modules").count() != 1
            || options.iter().any(|s| s.starts_with("--k-modules") && s != "--k-modules")
            || !first_positional(options).is_some_and(|s| Path::new(s).is_dir())
            || options.iter().any(|s| matches!(s.as_str(), "--entry" | "--guard-sums" | "--owner")
                || s.starts_with("--buffers") || s.starts_with("--entry=")))
    {
        eprintln!("--k-modules selects every K root for check or build of a directory");
        process::exit(2);
    }
    let experiment = if thin_lto::requested(options) {
        Some("--thin-lto")
    } else if options.iter().any(|s| s.starts_with("--prefix-out") || s.starts_with("--guard-range")) {
        Some("--prefix-output")
    } else if options.iter().any(|s| s.starts_with("--inline-record")) {
        Some("--inline-records")
    } else {
        None
    };
    if let Some(flag) = experiment {
        if args[0] != "build" {
            eprintln!("{flag} is only available for standalone K builds");
            process::exit(2);
        }
        if let Err(e) = owner_cmd::validate_experiment(options, flag) {
            eprintln!("{e}");
            process::exit(2);
        }
    }
    if args[1..].iter().any(|s| s.starts_with("--paged"))
        && (args[0] != "build" || args[1..].iter().any(|s| s == "--exe" || s.starts_with("--exe="))) {
        eprintln!("--paged requires build --owner Name --emit-abi <dir>");
        process::exit(2);
    }
    if args[0] == "run" || (args[0] == "build" && args[1..].iter().any(|s| s == "--exe" || s.starts_with("--exe="))) {
        process::exit(bridge::program::command(&args[1..], args[0] == "run"));
    }
    if options.iter().any(|s| s.starts_with("--cache-mixed")) {
        eprintln!("--cache-mixed requires build --exe or run with a script");
        process::exit(2);
    }
    let mut native = false;
    for arg in &args[1..] {
        if matches!(arg.as_str(), "--asm" | "--check-asm") {
            if native || args[0] != "build" {
                eprintln!("select one of --asm or --check-asm for build only");
                process::exit(2);
            }
            native = true;
        } else if arg.starts_with("--asm=") || arg.starts_with("--check-asm=") {
            eprintln!("--asm and --check-asm take no value");
            process::exit(2);
        }
    }
    let json = args.iter().any(|a| a == "--json");
    let rc = match args[0].as_str() {
        "lower-k" => cmd_lower_k(&args[1..]),
        "check" => cmd_check(&args[1..], json, target),
        "verify" => verify_cmd::cmd_verify(&args[1..], json, target),
        "bridge" => bridge::command(&args[1..]),
        "build" => build_cmd::cmd_build(&args[1..], json, target),
        "test" => cmd_test(&args[1..], json, target),
        "fmt" => cmd_fmt(&args[1..]),
        "query" => verify_cmd::cmd_query(&args[1..], json, target),
        "spec-lock" => verify_cmd::cmd_spec_lock(&args[1..], json),
        "audit" => verify_cmd::cmd_audit(&args[1..], json),
        other => {
            eprintln!("error: unknown subcommand `{other}`");
            print_help();
            2
        }
    };
    process::exit(rc);
}

fn print_help() {
    println!(
        "laser v2 (Beam syntax + TypedIR + Octagon/Farkas + Pilot + C11 + Sunfish + Lean 4)\n\n\
         Standalone usize: check, verify, build --target=native32|native64|wasm32 (test: native only).\n\
         Usage:\n\
           laser --version\n\
           laser check <file.lsr|file.lsrk|dir> [--k-modules] [--std-dir <dir>] [--json]\n\
           laser check <file.lsrk|file.ts> [--entry <fn>] [--buffers=snapshot|--buffers=loan] [--guard-sums] [--json]\n\
           laser verify <file.lsr> [--std-dir <dir>] [--lean|--tier1-only] [--explain] [--json]\n\
           laser run <file.lsrk|file.ts> [--entry <fn>] [--buffers=snapshot|--buffers=loan] [--release] [--guard-sums] [--cache-mixed] [-- [--lines] <u32>...]\n\
           laser build <file.lsrk|file.ts> --exe <new-file> [--entry <fn>] [--buffers=snapshot|--buffers=loan] [--release] [--guard-sums] [--cache-mixed] [--json]\n\
           Native K projects also accept --batch-lean[=N] with run or build --exe (1..24 replay workers, default 8 when batched)\n\
           laser bridge <dir> --out <new-dir> [--release] [--guard-sums] [--seal] [--buffers=snapshot|--buffers=loan] [--json]\n\
           laser bridge <out> --check <bundle-digest> [--json]\n\
           laser build <file.lsrk> --release --emit-object-listing <new-dir> [--lean|--tier1-only] [--static-lib <lib.a>] [--emit-abi <dir>] [--json] (standalone native, requires llvm-objdump)\n\
           laser build <file.lsrk> --release --prefix-output <function> [--guard-ranges] [--inline-records] --emit-abi <dir> [--static-lib <lib.a>] [--json] (experimental checked output, Lean required)\n\
           laser build <file.lsrk> --release --inline-records --emit-abi <dir> [--static-lib <lib.a>] [--json] (experimental private loop hints, Lean required)\n\
           laser build <file.lsrk> --release --thin-lto --emit-abi <new-dir> --static-lib <new-dir/libNAME.a> [--symbol-prefix <pfx>] [--json] (experimental, requires llvm-ar and an LTO linker)\n\
           laser build <file.lsrk> --asm|--check-asm --emit-abi <dir> [--static-lib <lib.a>] [--release] [--json]\n\
           laser build <file.lsrk> [--owner <Name> [--paged]] --emit-abi <dir> [--guard-loops] [--guard-sums] [--static-lib <lib.a>] [--release] [--lean|--tier1-only] [--json]\n\
           laser build <file.lsr|file.lsrk|dir> [--k-modules] [--std-dir <dir>] [--dev|--release] [--lean|--tier1-only] [--batch-lean[=N]] [--force-all-checks] [--symbol-prefix <pfx>] [--emit-abi <dir>] [--emit-inline-header <file.h>] [--static-lib <lib.a>] [--target=wasm32 --wasm-export <fn> --wasm-ld-arg <arg> --wasm-opt-size --wasm-shim <c> --wasm-custom-section <name=path>] [--json]\n\
           laser test <file.lsr|file.lsrk> [--std-dir <dir>] [--pilot-fuel <steps>] [--json]\n\
           laser fmt <file.lsr> [--check] [--stdout]\n\
           laser lower-k <file.lsrk>    (experimental single-file K to Beam)\n\
           laser fmt <file.lsrk> [--spaces|--readable] [--check] [--stdout]\n\
           laser query effects <file.lsr|file.lsrk> <fn> [--target=native64|native32|wasm32] [--std-dir <dir>] [--json]\n\
           laser query facts <file.lsr|file.lsrk>:<line> [--std-dir <dir>] [--json]\n\
           laser query parents <before.lsrk> <after.lsrk> [--json]\n\
           laser query layout <file.lsr|file.lsrk> <Type> [--target=native64|native32|wasm32] [--std-dir <dir>] [--json]\n\
           laser query checks <file.lsr|file.lsrk> <fn|Owner.method> [--std-dir <dir>] [--json]\n\
           laser spec-lock <file.lsr> [--std-dir <dir>] [--json]\n\
           laser audit <file.lsr> [--std-dir <dir>] [--lean|--tier1-only] [--json]\n\n\
         Portable ABI builds, verify and audit require Lean 4 witness checking by default\n\
         (fail-closed if `laser-lean-check` is absent). Pass `--tier1-only` to opt out explicitly\n\
         (stamped `UNVERIFIED --tier1-only` in generated provenance banners)."
    );
}

pub(crate) fn std_dir_arg(args: &[String]) -> Option<PathBuf> {
    args.windows(2)
        .find(|w| w[0] == "--std-dir")
        .map(|w| PathBuf::from(&w[1]))
}

pub(crate) fn first_positional(args: &[String]) -> Option<&str> {
    let mut skip_next = false;
    for a in args {
        if skip_next {
            skip_next = false;
            continue;
        }
        if matches!(
            a.as_str(),
            "--std-dir"
                | "--owner"
                | "--pilot-fuel"
                | "--prefix-output"
                | "--emit-abi"
                | "--emit-object-listing"
                | "--emit-inline-header"
                | "--static-lib"
                | "--symbol-prefix"
                | "-o"
                | "--out"
                | "--target"
                | "--wasm-export"
                | "--wasm-ld-arg"
                | "--wasm-shim"
                | "--wasm-custom-section"
        ) {
            skip_next = true;
            continue;
        }
        if !a.starts_with('-') {
            return Some(a.as_str());
        }
    }
    None
}

pub(crate) fn file_has_imports(path: &Path) -> bool {
    // The Beam loader resolves even the entry by module name + ".lsr".
    // Never let an unsupported K use statement select a sibling Beam file.
    if path.extension().is_some_and(|ext| ext == "lsrk") {
        return fs::read_to_string(path).is_ok_and(|s| laser_syntax::compact::has_native_import(&s));
    }
    if path.extension().is_none_or(|ext| ext != "lsr") {
        return false;
    }
    fs::read_to_string(path)
        .map(|s| s.lines().any(|l| l.trim_start().starts_with("use ")))
        .unwrap_or(false)
}

pub(crate) fn byte_offset_to_line_col(src: &str, byte_off: u32) -> (usize, usize) {
    let idx = (byte_off as usize).min(src.len());
    let mut line = 1usize;
    let mut col = 1usize;
    for (i, b) in src.bytes().enumerate() {
        if i >= idx {
            break;
        }
        if b == b'\n' {
            line += 1;
            col = 1;
        } else {
            col += 1;
        }
    }
    (line, col)
}

pub(crate) fn format_span_loc(src: Option<&str>, span: laser_syntax::Span) -> String {
    if let Some(s) = src {
        let (line, col) = byte_offset_to_line_col(s, span.start);
        format!("line {line}:{col} ({}..{})", span.start, span.end)
    } else {
        format!("{}..{}", span.start, span.end)
    }
}

fn portable_k(src: &str) -> Result<String, String> {
    let (beam, variants) = laser_syntax::compact::lower_with_asm(src)?;
    if !variants.is_empty() {
        eprintln!("K: portable body only. Assembly is outside verification. For native alternatives use build --asm or --check-asm.");
    }
    Ok(beam)
}

fn cmd_lower_k(args: &[String]) -> i32 {
    let [path] = args else {
        eprintln!("usage: laser lower-k <file.lsrk>");
        return 2;
    };
    let result = fs::read_to_string(path)
        .map_err(|e| e.to_string())
        .and_then(|source| if laser_syntax::compact::has_native_import(&source) {
            laser_syntax::compact::lower_native_module(&source).map(|m| m.beam)
        } else {
            portable_k(&source)
        })
        .and_then(|beam| format_source(&beam).map_err(|e| format!("{e:?}")));
    match result {
        Ok(beam) => {
            print!("{beam}");
            0
        }
        Err(e) => {
            eprintln!("{path}: {e}");
            1
        }
    }
}

pub(crate) fn load_module(path: &str) -> Result<(String, String), String> {
    let src = fs::read_to_string(path).map_err(|e| format!("failed to read `{path}`: {e}"))?;
    let src = if path.ends_with(".lsrk") {
        portable_k(&src).map_err(|e| format!("{path}: {e}"))?
    } else {
        src
    };
    let name = Path::new(path)
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("module")
        .to_string();
    Ok((name, src))
}

fn mapped_input(path: &str) -> Result<(String, String, Option<laser_syntax::compact::SourceMap>), String> {
    if !path.ends_with(".lsrk") {
        return load_module(path).map(|(name, src)| (name, src, None));
    }
    let source = fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))?;
    mapped_k(path, &source)
}

fn mapped_k(path: &str, source: &str) -> Result<(String, String, Option<laser_syntax::compact::SourceMap>), String> {
    let (beam, variants, map) = laser_syntax::compact::lower_mapped(source)
        .map_err(|e| format!("{path}: {e}"))?;
    if !variants.is_empty() {
        eprintln!("K: portable body only. Assembly is outside verification. For native alternatives use build --asm or --check-asm.");
    }
    let name = Path::new(path).file_stem().and_then(|s| s.to_str()).unwrap_or("module");
    Ok((name.to_owned(), beam, Some(map)))
}

fn cmd_check(args: &[String], json: bool, target: Target) -> i32 {
    let Some(path) = first_positional(args) else {
        eprintln!("usage: laser check <file.lsr> [--std-dir <dir>] [--json]");
        return 2;
    };
    let std_dir = std_dir_arg(args);
    let t0 = Instant::now();
    let p = Path::new(path);
    let k_source = if !p.is_dir() && path.ends_with(".lsrk") {
        match fs::read_to_string(p) {
            Ok(source) => Some(source),
            Err(e) => {
                eprintln!("{path}: {e}");
                return 2;
            }
        }
    } else {
        None
    };
    if let Some(rc) = bridge::check_program(args, path, k_source.as_deref(), json) {
        return rc;
    }
    let imports = k_source.as_deref().map_or_else(
        || file_has_imports(p), laser_syntax::compact::has_native_import,
    );
    if p.is_dir() || imports {
        let k_dir = args.iter().any(|s| s == "--k-modules");
        let (mut prog, selection) = match project::load(p, std_dir.as_deref(), k_dir) {
            Ok(pair) => pair,
            Err(e) => {
                if json {
                    println!(r#"{{"file":{},"ok":false,"diagnostics":[{{"code":"project","severity":"Error","message":{}}}]}}"#, jstr(path), jstr(&e));
                } else {
                    eprintln!("{e}");
                }
                return 2;
            }
        };
        let module_count = prog.modules.len();
        let mut all_diags: Vec<(Option<&str>, Option<String>, Diagnostic)> = prog
            .diagnostics
            .iter()
            .cloned()
            .map(|d| (None, None, d))
            .collect();
        let mut checks_deleted = 0u32;
        let mut checks_total = 0u32;
        for m in &mut prog.modules {
            let rep = verify_module(m);
            let vac = audit_spec_vacuity(m);
            checks_deleted += rep.functions.iter().map(|f| f.checks_deleted).sum::<u32>();
            checks_total += rep.functions.iter().map(|f| f.checks_total).sum::<u32>();
            for mut d in m.diagnostics.iter().cloned().chain(vac) {
                if let Some(map) = prog.k_sources.get(&m.name) {
                    if let Some(o) = map.origin(d.span) {
                        if o.expansion != "verbatim" {
                            d.span = o.span;
                        }
                    }
                    all_diags.push((Some(&map.source), Some(project::source_name(&m.name)), d));
                } else {
                    all_diags.push((Some(&m.source), None, d));
                }
            }
        }
        let elapsed_ms = t0.elapsed().as_secs_f64() * 1000.0;
        let ok = all_diags.iter().all(|(_, _, d)| d.severity != Severity::Error);
        if json {
            let dj: Vec<String> = all_diags
                .iter()
                .map(|(src_opt, file, d)| {
                    let filename = file.as_deref().map_or_else(String::new, |s| format!(r#""file":{},"#, jstr(s)));
                    let (line, col) = src_opt
                        .as_deref()
                        .map(|s| byte_offset_to_line_col(s, d.span.start))
                        .unwrap_or((0, 0));
                    format!(
                        "{{{filename}\"code\":{},\"severity\":{},\"line\":{},\"col\":{},\"span\":[{},{}],\"message\":{},\"hint\":{}}}",
                        jstr(d.code),
                        jstr(&format!("{:?}", d.severity)),
                        line,
                        col,
                        d.span.start,
                        d.span.end,
                        jstr(&d.message),
                        d.hint.as_deref().map(jstr).unwrap_or_else(|| "null".into()),
                    )
                })
                .collect();
            println!(
                "{{\"file\":{}{selection},\"modules\":{},\"ok\":{},\"elapsed_ms\":{:.3},\"checks_deleted\":{},\"checks_total\":{},\"diagnostics\":[{}]}}",
                jstr(path),
                module_count,
                ok,
                elapsed_ms,
                checks_deleted,
                checks_total,
                dj.join(",")
            );
        } else {
            println!(
                "check {path} ({} modules): {} ({:.2} ms, {} diags, {checks_deleted}/{checks_total} checks deleted)",
                module_count,
                if ok { "OK" } else { "FAILED" },
                elapsed_ms,
                all_diags.len(),
            );
            for (src_opt, file, d) in &all_diags {
                if let Some(file) = file {
                    print!("{file}: ");
                }
                println!(
                    "  [{}] {:?} {}: {}",
                    d.code,
                    d.severity,
                    format_span_loc(src_opt.as_deref(), d.span),
                    d.message
                );
                if let Some(h) = &d.hint {
                    println!("    hint: {h}");
                }
            }
        }
        return if ok { 0 } else { 1 };
    }
    let input = match k_source {
        Some(source) => mapped_k(path, &source),
        None => mapped_input(path),
    };
    let (name, src, map) = match input {
        Ok(v) => v,
        Err(e) => {
            eprintln!("{e}");
            return 2;
        }
    };
    let mut m = crate::elaborate_input(path, &name, &src, target);
    let rep = verify_module(&mut m);
    let vac = audit_spec_vacuity(&m);
    let elapsed_ms = t0.elapsed().as_secs_f64() * 1000.0;

    let mut all_diags = m.diagnostics.clone();
    all_diags.extend(vac);
    if let Some(map) = &map {
        for d in &mut all_diags {
            if let Some(o) = map.origin(d.span) {
                d.span = o.span;
                if let Some(line) = o.declaration {
                    d.message.push_str(&format!(" (field declared on K line {line})"));
                }
            }
        }
    }
    let ok = all_diags.iter().all(|d| d.severity != Severity::Error);

    if json {
        print_check_json(path, ok, elapsed_ms, &all_diags, &rep, &m);
    } else {
        target::label(&m, false);
        println!(
            "check {path}: {} ({:.2} ms, {} diags, {}/{} checks deleted)",
            if ok { "OK" } else { "FAILED" },
            elapsed_ms,
            all_diags.len(),
            rep.functions.iter().map(|f| f.checks_deleted).sum::<u32>(),
            rep.functions.iter().map(|f| f.checks_total).sum::<u32>(),
        );
        for d in &all_diags {
            println!(
                "  [{}] {:?} {}: {}",
                d.code,
                d.severity,
                format_span_loc(Some(map.as_ref().map_or(&src, |m| &m.source)), d.span),
                d.message
            );
            if let Some(h) = &d.hint {
                println!("    hint: {h}");
            }
        }
    }
    if ok { 0 } else { 1 }
}

// @ref LLP 0041#pilot-test-costs — each case starts with the same
// finite allowance. Neither native execution nor proof replay uses it.
fn test_fuel(args: &[String]) -> Result<u64, &'static str> {
    let mut limit = None;
    let mut it = args.iter();
    const BAD: &str = "--pilot-fuel needs a positive integer step count";
    while let Some(arg) = it.next() {
        let raw = if arg == "--pilot-fuel" {
            it.next().ok_or(BAD)?.as_str()
        } else if let Some(value) = arg.strip_prefix("--pilot-fuel=") {
            value
        } else {
            continue;
        };
        if limit.is_some() {
            return Err("specify --pilot-fuel only once");
        }
        if !raw.bytes().all(|b| b.is_ascii_digit()) {
            return Err(BAD);
        }
        limit = Some(raw.parse::<u64>().ok().filter(|&n| n > 0).ok_or(BAD)?);
    }
    Ok(limit.unwrap_or(5_000_000))
}

fn cmd_test(args: &[String], json: bool, target: Target) -> i32 {
    if args.iter().any(|a| a == "--symbol-prefix" || a.starts_with("--symbol-prefix=")) {
        eprintln!("error: `--symbol-prefix` is only supported on `laser build` (not `laser test`)");
        return 2;
    }
    let pilot_fuel = match test_fuel(args) {
        Ok(limit) => limit,
        Err(e) => {
            eprintln!("error: {e}");
            return 2;
        }
    };
    let Some(path) = first_positional(args) else {
        eprintln!(
            "usage: laser test <file.lsr|file.lsrk> [--std-dir <dir>] [--pilot-fuel <steps>] [--json]"
        );
        return 2;
    };
    let std_dir = std_dir_arg(args);
    let t0 = Instant::now();
    let p = Path::new(path);
    let is_multi = file_has_imports(p);

    let (mut modules, entry_idx) = if is_multi {
        let prog = match load_program_from_disk_with_std(p, std_dir.as_deref()) {
            Ok(pr) => pr,
            Err(e) => {
                eprintln!("{e}");
                return 2;
            }
        };
        if prog.has_errors() {
            for d in &prog.diagnostics {
                eprintln!("[{}] {}", d.code, d.message);
            }
            for m in &prog.modules {
                for d in &m.diagnostics {
                    eprintln!("{}", project::diagnostic(&prog, &m.name, d));
                }
            }
            return 1;
        }
        let entry_stem = p.file_stem().and_then(|s| s.to_str()).unwrap_or("module");
        let idx = prog
            .modules
            .iter()
            .position(|m| m.name == entry_stem)
            .unwrap_or(prog.modules.len().saturating_sub(1));
        (prog.modules, idx)
    } else {
        let (name, src) = match load_module(path) {
            Ok(v) => v,
            Err(e) => {
                eprintln!("{e}");
                return 2;
            }
        };
        let m = crate::elaborate_input(path, &name, &src, target);
        if m.has_errors() {
            for d in &m.diagnostics {
                eprintln!("[{}] {}", d.code, d.message);
            }
            return 1;
        }
        (vec![m], 0)
    };

    for m in &mut modules {
        let _rep = verify_module(m);
    }

    let size = target::label(&modules[entry_idx], json);
    let test_fns: Vec<(String, Ty)> = modules[entry_idx]
        .functions
        .iter()
        .filter(|f| f.name.starts_with("test_") && f.params.is_empty())
        .map(|f| (f.name.clone(), f.ret_ty))
        .collect();

    if test_fns.is_empty() {
        println!("no zero-arg `test_*` functions found in {path}");
        return 0;
    }

    // Arm 3: Pilot checked reference interpreter (single- or multi-module!).
    let mut pilot_results = Vec::new();
    let mut fuel_exhausted = 0;
    for (tf, _) in &test_fns {
        let mut pilot = if modules.len() > 1 {
            PilotState::new_program(&modules[entry_idx], &modules, pilot_fuel)
        } else {
            PilotState::new(&modules[entry_idx], pilot_fuel)
        };
        let out = pilot.eval_fn(tf, &mut []);
        if matches!(
            out,
            ExecOutcome::Trap(laser_pilot::PilotTrap::FuelExhausted)
        ) {
            fuel_exhausted += 1;
        }
        let val = match out {
            ExecOutcome::Return(Val::Bool(b)) => Ok(i128::from(b)),
            ExecOutcome::Return(Val::Int(n)) => Ok(n),
            other => Err(format!("{other:?}")),
        };
        pilot_results.push((tf.clone(), val));
    }

    // @ref LLP 0041#exact3-correctness-reports — use one result
    // type for both the prototype and the destination of each test.
    let mut driver = String::from("\n#include <stdio.h>\n#include <stdint.h>\n#include <stdbool.h>\n");
    let mut calls = String::new();
    for (tf, rty) in &test_fns {
        use std::fmt::Write as _;
        let (c_ret, conversion, cast) = match rty.representation() {
            Ty::Scalar(ScalarTy::Bool) => ("bool", "%d", "int"),
            Ty::Scalar(ScalarTy::U8) => ("uint8_t", "%u", "unsigned"),
            Ty::Scalar(ScalarTy::U32) => ("uint32_t", "%u", "unsigned"),
            Ty::Scalar(ScalarTy::U64) => ("uint64_t", "%llu", "unsigned long long"),
            Ty::Scalar(ScalarTy::I32) => ("int32_t", "%lld", "long long"),
            Ty::Scalar(ScalarTy::I64) => ("int64_t", "%lld", "long long"),
            _ => {
                eprintln!("{tf}: expected a bool or integer test result");
                return 1;
            }
        };
        if modules.len() > 1 {
            let _ = writeln!(driver, "extern uint32_t laser_{tf}({c_ret} *out_ret);");
        }
        let _ = writeln!(calls,
            r#"    {{ {c_ret} r = 0; uint32_t st = laser_{tf}(&r); printf("{tf} %u {conversion}\n", st, ({cast})r); }}"#);
    }
    driver.push_str("int main(void) {\n");
    driver.push_str(&calls);
    driver.push_str("    return 0;\n}\n");

    let tmp = env::temp_dir().join(format!("laser_3arm_{}", process::id()));
    let _ = fs::create_dir_all(&tmp);
    let bin_o3 = tmp.join("arm1_o3");
    let bin_ubsan = tmp.join("arm2_ubsan");

    if modules.len() == 1 {
        let m = &modules[0];
        let fast = emit_module(
            m,
            EmitOptions {
                force_all_checks: false,
                static_internal: false,
                header_inline: false,
                ..EmitOptions::default()
            },
        );
        let checked = emit_module(
            m,
            EmitOptions {
                force_all_checks: true,
                static_internal: false,
                header_inline: false,
                ..EmitOptions::default()
            },
        );
        if let Err(e) =
            compile_c_to_executable(&format!("{}{driver}", fast.c_source), &bin_o3, "-O3", false)
        {
            eprintln!("Arm 1 (-O3) compile error: {e}");
            let _ = fs::remove_dir_all(&tmp);
            return 1;
        }
        if let Err(e) = compile_c_to_executable(
            &format!("{}{driver}", checked.c_source),
            &bin_ubsan,
            "-O0",
            true,
        ) {
            eprintln!("Arm 2 (ASan/UBSan) compile error: {e}");
            let _ = fs::remove_dir_all(&tmp);
            return 1;
        }
    } else {
        let mut objs_o3 = Vec::with_capacity(modules.len());
        let mut objs_san = Vec::with_capacity(modules.len());
        for (idx, m) in modules.iter().enumerate() {
            let is_entry = idx == entry_idx;
            let fast = emit_module(
                m,
                EmitOptions {
                    force_all_checks: false,
                    static_internal: !is_entry,
                    header_inline: false,
                    ..EmitOptions::default()
                },
            );
            let checked = emit_module(
                m,
                EmitOptions {
                    force_all_checks: true,
                    static_internal: !is_entry,
                    header_inline: false,
                    ..EmitOptions::default()
                },
            );
            let o1 = tmp.join(format!("m_{idx}_o3.o"));
            let o2 = tmp.join(format!("m_{idx}_san.o"));
            if let Err(e) = compile_c_to_object(&fast.c_source, &o1, "-O3", false) {
                eprintln!("Arm 1 (-O3) module `{}` compile error: {e}", m.name);
                let _ = fs::remove_dir_all(&tmp);
                return 1;
            }
            if let Err(e) = compile_c_to_object(&checked.c_source, &o2, "-O0", true) {
                eprintln!("Arm 2 (ASan/UBSan) module `{}` compile error: {e}", m.name);
                let _ = fs::remove_dir_all(&tmp);
                return 1;
            }
            objs_o3.push(o1);
            objs_san.push(o2);
        }
        if let Err(e) = link_objects_with_c_driver(&objs_o3, &driver, &bin_o3, "-O3", false) {
            eprintln!("Arm 1 (-O3) link error: {e}");
            let _ = fs::remove_dir_all(&tmp);
            return 1;
        }
        if let Err(e) = link_objects_with_c_driver(&objs_san, &driver, &bin_ubsan, "-O0", true) {
            eprintln!("Arm 2 (ASan/UBSan) link error: {e}");
            let _ = fs::remove_dir_all(&tmp);
            return 1;
        }
    }
    let out_o3 = Command::new(&bin_o3).output().expect("run arm1");
    let out_ubsan = Command::new(&bin_ubsan).output().expect("run arm2");
    let _ = fs::remove_dir_all(&tmp);

    let s1 = String::from_utf8_lossy(&out_o3.stdout).to_string();
    let s2 = String::from_utf8_lossy(&out_ubsan.stdout).to_string();
    let mut passed = 0usize;
    let mut failed = 0usize;
    let mut failures = Vec::new();
    let mut o3_lines = s1.lines();
    let mut checked_lines = s2.lines();

    for (i, (tf, pval)) in pilot_results.iter().enumerate() {
        let l1 = o3_lines.next().unwrap_or("");
        let l2 = checked_lines.next().unwrap_or("");
        let expected_line = match pval {
            Ok(v) => format!("{tf} 0 {v}"),
            Err(_) => "TRAP".to_string(),
        };
        let is_pass = matches!(pval, Ok(1) | Ok(0))
            && out_o3.status.success()
            && out_ubsan.status.success()
            && l1 == expected_line
            && l2 == expected_line
            && match test_fns[i].1 {
                Ty::Scalar(ScalarTy::Bool) => pval == &Ok(1),
                _ => pval == &Ok(0),
            };
        if is_pass {
            passed += 1;
        } else {
            failed += 1;
            if json {
                failures.push(format!(
                    r#"{{"test":{},"pilot":{},"native-o3":{},"native-asan-ubsan":{},"o3_success":{},"checked_success":{}}}"#,
                    jstr(tf), jstr(&format!("{pval:?}")), jstr(l1), jstr(l2),
                    out_o3.status.success(), out_ubsan.status.success()
                ));
            } else {
                println!("  FAIL {tf}: pilot={pval:?} arm1=`{l1}` arm2=`{l2}`");
            }
        }
    }
    let elapsed_ms = t0.elapsed().as_secs_f64() * 1000.0;
    if json {
        println!(
            "{{\"ok\":{},\"passed\":{},\"failed\":{},\"pilot_fuel\":{pilot_fuel},\"fuel_exhausted\":{fuel_exhausted},\"arms\":[\"native-o3\",\"native-asan-ubsan\",\"pilot\"],\"failures\":[{}],\"elapsed_ms\":{:.3}{size}}}",
            failed == 0,
            passed,
            failed,
            failures.join(","),
            elapsed_ms
        );
    } else {
        if fuel_exhausted > 0 {
            println!(
                "  {fuel_exhausted} test(s) exhausted {pilot_fuel} Pilot steps. Raise --pilot-fuel <steps> to rerun."
            );
        }
        println!(
            "3-arm parity test {path}: {passed}/{} passed (Native -O3 == ASan/UBSan == Pilot) in {:.2} ms",
            test_fns.len(),
            elapsed_ms
        );
    }
    if failed == 0 { 0 } else { 1 }
}

fn cmd_fmt(args: &[String]) -> i32 {
    let Some(path) = first_positional(args) else {
        eprintln!("usage: laser fmt <file.lsr> [--check] [--stdout]");
        return 2;
    };
    let check_only = args.iter().any(|a| a == "--check");
    let to_stdout = args.iter().any(|a| a == "--stdout");
    let src = match fs::read_to_string(path) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("{e}");
            return 2;
        }
    };
    let formatted = if path.ends_with(".lsrk") {
        use laser_syntax::compact::Layout;
        let layout = if args.iter().any(|a| a == "--readable") {
            Layout::Readable
        } else if args.iter().any(|a| a == "--spaces") {
            Layout::Spaces
        } else {
            Layout::Compact
        };
        match bridge::format_k(&src, layout) {
            Ok(text) => text,
            Err(e) => {
                eprintln!("{path}: {e}");
                return 1;
            }
        }
    } else {
        match format_source(&src) {
            Ok(f) => f,
            Err(errs) => {
                for e in errs {
                    eprintln!("[{}] {}", e.code, e.message);
                }
                return 1;
            }
        }
    };
    if check_only {
        if src == formatted {
            return 0;
        }
        eprintln!("{path}: not canonically formatted");
        return 1;
    }
    if to_stdout {
        print!("{formatted}");
    } else if let Err(e) = fs::write(path, &formatted) {
        eprintln!("{e}");
        return 2;
    }
    0
}

fn print_check_json(
    path: &str,
    ok: bool,
    elapsed_ms: f64,
    diags: &[Diagnostic],
    rep: &laser_verify::VerifyReport,
    module: &IrModule,
) {
    let size = target::label(module, true);
    let dj: Vec<String> = diags
        .iter()
        .map(|d| {
            format!(
                "{{\"code\":{},\"severity\":{},\"span\":[{},{}],\"message\":{},\"hint\":{}}}",
                jstr(d.code),
                jstr(&format!("{:?}", d.severity)),
                d.span.start,
                d.span.end,
                jstr(&d.message),
                d.hint.as_deref().map(jstr).unwrap_or_else(|| "null".into()),
            )
        })
        .collect();
    println!(
        "{{\"file\":{},\"ok\":{},\"elapsed_ms\":{:.3},\"checks_deleted\":{},\"checks_total\":{},\"diagnostics\":[{}]{size}}}",
        jstr(path),
        ok,
        elapsed_ms,
        rep.functions.iter().map(|f| f.checks_deleted).sum::<u32>(),
        rep.functions.iter().map(|f| f.checks_total).sum::<u32>(),
        dj.join(",")
    );
}

pub(crate) fn jstr(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c < ' ' => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}
