//! `laser` CLI — Agent-Oracle compiler frontend for Laser v2 (`LLP 0011.000 §5, §8`).
//!
//! Subcommands (all supporting `--json` structured agent output with zero fail-fast):
//! - `laser check <file.lsr> [--json]`
//! - `laser verify <file.lsr> [--explain] [--json]`
//! - `laser build <file.lsr> [--dev|--release] [--emit-abi <dir>] [--json]`
//! - `laser test <file.lsr|file.lsrk>... [--arm <name>] [--json]` (three arms by default)
//! - `laser fmt <file.lsr> [--check] [--stdout]`
//! - `laser query facts <file.lsr|file.lsrk>:<line>`
//! - `laser query layout <file.lsr> <Type>`
//! - `laser query checks <file.lsr|file.lsrk> <fn|Owner.method>`
//! - `laser spec-lock <file.lsr> [--json]`
//! - `laser audit <file.lsr> [--json]`
//!
//! @ref LLP 0011#4-verification-explicit-tcb-ledger--agent-native-tooling — CLI

mod bridge;
mod inline_import;
mod region_input;
mod native_bundle;
mod prove_asm;
mod project;
mod build_cmd;
mod owner_cmd;
mod host_cmd;
mod join;
mod feedback;
mod thin_lto;
mod target;
mod test_cmd;
use target::Target;
#[cfg(test)]
mod compact_tests;
mod verify_cmd;
mod effects;

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process;
use std::time::Instant;

use laser_ir::*;
#[cfg(test)]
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
    let args: Vec<String> = env::args_os().skip(1).map(|s| {
        s.into_string().unwrap_or_else(|_| {
            eprintln!("arguments must be UTF-8");
            process::exit(2)
        })
    }).collect();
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
    // @ref LLP 0046.025#revision — a subset is never a standalone
    // request and cannot be ignored by a different dispatch path.
    if options.iter().any(|s| s.starts_with("--machine-entry") || s.starts_with("--commute-edits") || s.starts_with("--observe-values"))
        && (args[0] != "build" || !options.iter().any(|s| s == "--prove-asm"))
    {
        eprintln!("--machine-entry requires build --prove-asm");
        process::exit(2);
    }
    if options.iter().any(|s| s.starts_with("--fixed-view"))
        && (args[0] != "build" || !["--prove-asm", "--emit-caller", "--value-result"]
            .iter().all(|flag| options.iter().any(|s| s == flag)))
    {
        eprintln!("--fixed-view requires build --prove-asm --emit-caller --value-result");
        process::exit(2);
    }
    if options.iter().any(|s| s.starts_with("--model-reference") || s.starts_with("--require-model-reference-id"))
        && (args[0] != "build" || !["--prove-asm", "--emit-caller", "--require-model-eq", "--model-reference"]
            .iter().all(|flag| options.iter().any(|s| s == flag)))
    {
        eprintln!("--model-reference requires build --prove-asm --emit-caller --require-model-eq");
        process::exit(2);
    }
    if options.iter().any(|s| s.starts_with("--open-calls"))
        && (args[0] != "build" || !["--prove-asm", "--emit-caller", "--open-calls"]
            .iter().all(|flag| options.iter().any(|s| s == flag)))
    {
        eprintln!("--open-calls requires build --prove-asm --emit-caller");
        process::exit(2);
    }
    if options.iter().any(|s| s.starts_with("--require-model-eq"))
        && (args[0] != "build" || !options.iter().any(|s| s == "--prove-asm")
            || !options.iter().any(|s| s == "--emit-caller"))
    {
        eprintln!("--require-model-eq requires build --prove-asm --emit-caller");
        process::exit(2);
    }
    if options.iter().any(|s| s.starts_with("--emit-caller"))
        && (args[0] != "build" || !options.iter().any(|s| s == "--prove-asm"))
    {
        eprintln!("--emit-caller requires build --prove-asm");
        process::exit(2);
    }
    if options.iter().any(|s| s.starts_with("--asm-only"))
        && (args[0] != "build" || !options.iter().any(|s| s == "--prove-asm"))
    {
        eprintln!("--asm-only requires build --prove-asm");
        process::exit(2);
    }
    if options.iter().any(|s| s.starts_with("--asm-for"))
        && (args[0] != "build" || !options.iter().any(|s| s == "--prove-asm"))
    {
        eprintln!("--asm-for requires build --prove-asm");
        process::exit(2);
    }
    if options.iter().any(|s| s.starts_with("--borrowed-view") || s.starts_with("--checked-writer")) {
        if args[0] != "build" {
            eprintln!("--borrowed-view and --checked-writer are build options");
            process::exit(2);
        }
        if let Err(e) = owner_cmd::validate_experiment(options, "--borrowed-view") {
            eprintln!("{e}");
            process::exit(2);
        }
    }
    let block_mode = if options.iter().any(|s| s.starts_with("--portable-blocks")) {
        Some("--portable-blocks")
    } else if options.iter().any(|s| s.starts_with("--prove-asm")) {
        Some("--prove-asm")
    } else {
        None
    };
    let entry_query = args[0] == "query" && args.get(1).is_some_and(|s| s == "entry");
    if block_mode.is_none() && options.iter().any(|s| s.starts_with("--value-result") || s.starts_with("--value-calls") || s.starts_with("--group-no-builtins") || s.starts_with("--require-loop-words") || s.starts_with("--unroll-loop") || s.starts_with("--require-linked-fold") || (!entry_query && s.starts_with("--require-linked-entries")) || s.starts_with("--require-linked-call") || s.starts_with("--inline-edge") || s.starts_with("--codegen-group") || s.starts_with("--require-object-leaf")) {
        eprintln!("--codegen-group, --inline-edge, --value-result, --value-calls, --group-no-builtins, --require-object-leaf, --require-linked-entries and --require-linked-call require --prove-asm or --portable-blocks. --require-loop-words, --unroll-loop and --require-linked-fold require --prove-asm");
        process::exit(2);
    }
    if block_mode.is_none() && options.iter().any(|s| s.starts_with("--storage")) {
        eprintln!("--storage requires build --prove-asm or --portable-blocks");
        process::exit(2);
    }
    if let Some(flag) = block_mode {
        if args[0] != "build" {
            eprintln!("{flag} is a build option");
            process::exit(2);
        }
        if let Err(e) = owner_cmd::validate_experiment(options, flag) {
            eprintln!("{e}");
            process::exit(2);
        }
    }
    if options.iter().any(|s| s.starts_with("--join-beam")) {
        process::exit(join::command(&args[0], options));
    }
    if options.iter().any(|s| s.starts_with("--emit-object-listing"))
        && (args[0] != "build" || options.iter().any(|s| s == "--exe" || s.starts_with("--exe=")))
    {
        eprintln!("--emit-object-listing applies to laser build only");
        process::exit(2);
    }
    if args[0] != "test"
        && options.iter().any(|s| s == "--arm" || s.starts_with("--arm="))
    {
        eprintln!("--arm applies to laser test only");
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
    if args[0] != "test" && options.iter().any(|s| s.starts_with("--native-timeout-ms")) {
        eprintln!("--native-timeout-ms applies to laser test only");
        process::exit(2);
    }
    let target = Target::parse(&args[0], options).unwrap_or_else(|e| {
        eprintln!("{e}");
        process::exit(2)
    });
    if options.iter().any(|s| s.starts_with("--host")) {
        if args[0] != "build" {
            eprintln!("--host applies to build only");
            process::exit(2);
        }
        process::exit(host_cmd::command(options, target, None));
    }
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
    let experiment = if block_mode.is_some() || options.iter().any(|a| a=="--borrowed-view") {
        None // Proof-mode options, including inlining, were checked before dispatch.
    } else if thin_lto::requested(options) {
        Some("--thin-lto")
    } else if options.iter().any(|s| s.starts_with("--prefix-out") || s.starts_with("--guard-range")) {
        Some("--prefix-output")
    } else if options.iter().any(|s| s == "--inline-record") {
        Some("--inline-record")
    } else if options.iter().any(|s| s.starts_with("--inline-record")) {
        Some("--inline-records")
    } else {
        None
    };
    if let Some(flag) = experiment {
        if args[0] != "build" {
            eprintln!("{flag} is only available for K builds");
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
        "test-region" => test_cmd::test_region(&args[1..]),
        "test" => test_cmd::run(&args[1..], json, target),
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
           laser build <file.lsrk> --release --inline-record <function> [--asm|--check-asm] --emit-abi <dir> [--static-lib <lib.a>] [--json] (experimental record hint)\n\
           laser build <file.lsrk> --release --prove-asm --machine-entry FILE.lsrm [--commute-edits VIEW:N | --observe-values] [--require-linked-entries IMAGE] --emit-abi DIR --static-lib DIR/libNAME.a [--json] (experimental Darwin Arm64)\n\
           laser build <file.lsrk> --release (--prove-asm [--asm-only NAME[,NAME...] | --asm-for PUBLIC_OPERATION] [--emit-caller MODULE.FN[,MODULE.FN...] [--open-calls] [--fixed-view MODULE.FN=N[,...]] [--require-model-eq A=B[,C=D...] [--model-reference FILE.lsrk [--require-model-reference-id HEX]]]] [--require-loop-words CALLER=PROVIDER[+PROVIDER...][@N|@inner:N] [--unroll-loop MODULE.FN=WIDTH[+ACC] [--require-linked-fold zero=IMAGE|raw=IMAGE]]] | --portable-blocks) [--codegen-group MODULE,MODULE... [--group-no-builtins] [--inline-edge CALLER=CALLEE[,...] | --inline-edge value:CALLER=value:CALLEE[,...]]] [--value-result MODULE.FN[,MODULE.FN...] [--value-calls]] [--require-object-leaf MODULE.FN[,MODULE.FN...]] [--require-linked-entries IMAGE [--require-linked-call MODULE.FN=SYMBOL[,...]]] [--storage sibling.lsrk] [--inline-record <function>] --emit-abi <new-dir> --static-lib <new-dir/libNAME.a> [--json] (experimental Lean model, native Arm64)\n\
           laser build <entry.lsrk> --release --inline-record <import> --emit-abi <new-dir> --static-lib <new-dir/libNAME.a> [--lean] [--json] (experimental checked import)\n\
           laser build <file.lsrk> --release --inline-records --emit-abi <dir> [--static-lib <lib.a>] [--json] (experimental private loop hints, Lean required)\n\
           laser build <file.lsrk> --release --thin-lto --emit-abi <new-dir> --static-lib <new-dir/libNAME.a> [--symbol-prefix <pfx>] [--json] (experimental, requires llvm-ar and an LTO linker)\n\
           laser build <file.lsrk> --asm|--check-asm --emit-abi <dir> [--static-lib <lib.a>] [--release] [--json]\n\
           laser build <file.lsrk> --host [--release] (--emit-abi <dir> [--static-lib <lib.a>] | --target=wasm32 -o <file.wasm>) [--json] (extern fn, all runtime checks, no proof)\n\
           laser build <file.lsrk> --owner <Name> --target=wasm32 -o <file.wasm> [--release] [--lean|--tier1-only] [--json]\n\
           laser build <file.lsrk> --release --borrowed-view [--checked-writer] --emit-abi <dir> [--static-lib <lib.a>] [--json]\n\
           laser build <file.lsrk> [--owner <Name> [--paged] [--target=native32|native64]] --emit-abi <dir> [--guard-loops] [--guard-sums] [--static-lib <lib.a>] [--release] [--lean|--tier1-only] [--json]\n\
           laser build <file.lsr|file.lsrk|dir> [--k-modules] [--std-dir <dir>] [--dev|--release] [--lean|--tier1-only] [--batch-lean[=N]] [--force-all-checks] [--symbol-prefix <pfx>] [--emit-abi <dir>] [--emit-inline-header <file.h>] [--static-lib <lib.a>] [--target=wasm32 --wasm-export <fn> --wasm-ld-arg <arg> --wasm-opt-size --wasm-shim <c> --wasm-custom-section <name=path>] [--json]\n\
           laser test <file.lsr|file.lsrk>... [--arm pilot|native-o3|native-asan-ubsan] [--std-dir <dir>] [--pilot-fuel <steps>] [--native-timeout-ms <ms>] [--json]\n\
           laser fmt <file.lsr> [--check] [--stdout]\n\
           laser lower-k <file.lsrk>    (experimental single-file K to Beam)\n\
           laser lower-k|build <file.lsrk> --join-beam=FILE.lsr    (one flat scope, including private helpers. Use build for execution)\n\
           laser fmt <file.lsrk> [--spaces|--readable] [--check] [--stdout]\n\
           laser test-region <file.lsrk> (<graph.lsrm> | --place-arm64=fn[,local=xN...][,minlen@wN]) --replay cases [--exact-body [--caller name] [--exact-step-limit N]] [--json]\n\
           laser query edit <file.lsrk> module.function [module.function ...] --proof-input\n\
           laser query region <file.lsrk> (<graph.lsrm> | --place-arm64=fn[,local=xN...][,minlen@wN]) [--replay cases [--budgets graph pilot]] [--strict] [--json | --listing | --value-input [--caller name [--clients fn,... | --project-clients module.fn,...]] | --loan-proof source reload-byte lane target access-byte | (--interval-proof | --interval-bounds) table source reload-byte lane target access-byte]\n\
           laser query entry <file.lsrk> --compose NAME --providers NAME[,NAME...] --proof-input\n\
           laser query entry <file.lsrk> --compose NAME --providers NAME[,NAME...] --body FILE.lsrm ... [--symbol-prefix P] [--require-linked-entries IMAGE] --json\n\
           laser query entry <file.lsrk> <procedure.lsrm> [--symbol-prefix P] [--require-linked-entries IMAGE] [--refine-bits N] [--json | --proof-input [--with-source [--with-labels] [--also-source NAME]... [--also-entry FILE.lsrm]... [--with-caller FILE.lsrm]]]\n\
           laser query machine <file.lsrk> <function> [--json] [--proof-input]\n\
           laser query effects <file.lsr|file.lsrk> <fn> [--target=native64|native32|wasm32] [--std-dir <dir>] [--json]\n\
           laser query facts <file.lsr|file.lsrk>:<line> [--std-dir <dir>] [--json]\n\
           laser query parents <before.lsrk> <after.lsrk> [--json]\n\
           laser query layout <file.lsr|file.lsrk> <Type|function --local binding> [--target=native64|native32|wasm32] [--std-dir <dir>] [--json]\n\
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
                | "--local"
                | "--owner"
                | "--pilot-fuel"
                | "--native-timeout-ms"
                | "--prefix-output"
                | "--inline-record"
                | "--emit-caller"
                | "--fixed-view"
                | "--require-model-eq"
                | "--model-reference"
                | "--require-model-reference-id"
                | "--asm-only"
                | "--value-result"
                | "--require-loop-words"
                | "--unroll-loop"
                | "--require-linked-fold"
                | "--machine-entry"
                | "--commute-edits"
                | "--require-linked-entries"
                | "--require-linked-call"
                | "--inline-edge"
                | "--codegen-group"
                | "--require-object-leaf"
                | "--asm-for"
                | "--storage"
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

// @ref LLP 0041.005#lowering-for-inspection — Beam has implicit host
// calls. Recompiling a formatted view must not hide an unresolved K name.
fn checked_view(path: &Path, source: &str) -> Result<String, String> {
    let reject = |d: &Diagnostic| format!("[{}] {}", d.code, d.message);
    if laser_syntax::compact::has_native_import(source) {
        let graph = load_k_program(path)?;
        if let Some(d) = graph.diagnostics.iter()
            .chain(graph.modules.iter().flat_map(|m| &m.diagnostics))
            .find(|d| d.severity == Severity::Error)
        {
            return Err(reject(d));
        }
        let stem = path.file_stem().and_then(|s| s.to_str()).ok_or("invalid K entry")?;
        if graph.k_sources.get(stem).is_none_or(|map| map.source != source) {
            return Err("K input changed during lowering".into());
        }
        return graph.modules.into_iter().find(|m| m.name == stem)
            .map(|m| m.source).ok_or_else(|| "missing checked K entry".into());
    }
    let beam = portable_k(source)?;
    let module = elaborate_k("view", &beam, &[], None).0;
    if let Some(d) = module.diagnostics.iter().find(|d| d.severity == Severity::Error) {
        return Err(reject(d));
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
        .and_then(|source| checked_view(Path::new(path), &source))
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

// @ref LLP 0046.047.002#revision — these spans are already K
// coordinates. They never enter IR or certificate identities.
fn membership_warnings(
    map: &laser_syntax::compact::SourceMap,
) -> impl Iterator<Item = Diagnostic> + '_ {
    map.membership_warnings.iter().map(|(span, message)| Diagnostic {
        code: "K_DUPLICATE_VALUE",
        severity: Severity::Warning,
        span: *span,
        message: message.clone(),
        hint: Some("Remove duplicates. For one distinct value, use a parenthesized equality and keep any surrounding negation.".into()),
    })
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
    if let Some(source) = k_source.as_deref().filter(|s| laser_syntax::compact::has_host(s)) {
        return host_cmd::command(args, target, Some(source));
    }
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
            if let Some(map) = prog.k_sources.get(&m.name) {
                all_diags.extend(membership_warnings(map).map(|d| {
                    (Some(map.source.as_str()), Some(project::source_name(&m.name)), d)
                }));
            }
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
        all_diags.extend(membership_warnings(map));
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
