//! `laser` CLI — Agent-Oracle compiler frontend for Laser v2 (`LLP 0011.000 §5, §8`).
//!
//! Subcommands (all supporting `--json` structured agent output with zero fail-fast):
//! - `laser check <file.lsr> [--json]`
//! - `laser verify <file.lsr> [--explain] [--json]`
//! - `laser build <file.lsr> [--dev|--release] [--emit-abi <dir>] [--json]`
//! - `laser test <file.lsr> [--json]` (3-arm differential parity + PBT falsification!)
//! - `laser fmt <file.lsr> [--check] [--stdout]`
//! - `laser query facts <file.lsr>:<line>`
//! - `laser query layout <file.lsr> <Type>`
//! - `laser query checks <file.lsr> <fn>`
//! - `laser spec-lock <file.lsr> [--json]`
//! - `laser audit <file.lsr> [--json]`
//!
//! @ref LLP 0011#4-verification-explicit-tcb-ledger--agent-native-tooling — CLI

mod build_cmd;
mod verify_cmd;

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

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() || matches!(args[0].as_str(), "-h" | "--help" | "help") {
        print_help();
        return;
    }
    let json = args.iter().any(|a| a == "--json");
    let rc = match args[0].as_str() {
        "check" => cmd_check(&args[1..], json),
        "verify" => verify_cmd::cmd_verify(&args[1..], json),
        "build" => build_cmd::cmd_build(&args[1..], json),
        "test" => cmd_test(&args[1..], json),
        "fmt" => cmd_fmt(&args[1..]),
        "query" => verify_cmd::cmd_query(&args[1..], json),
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
         Usage:\n\
           laser check <file.lsr|dir> [--std-dir <dir>] [--json]\n\
           laser verify <file.lsr> [--std-dir <dir>] [--lean|--tier1-only] [--explain] [--json]\n\
           laser build <file.lsr|dir> [--std-dir <dir>] [--dev|--release] [--lean|--tier1-only] [--symbol-prefix <pfx>] [--emit-abi <dir>] [--emit-inline-header <file.h>] [--static-lib <lib.a>] [--target=wasm32 --wasm-export <fn> --wasm-opt-size --wasm-shim <c> --wasm-custom-section <name=path>] [--json]\n\
           laser test <file.lsr> [--std-dir <dir>] [--json]\n\
           laser fmt <file.lsr> [--check] [--stdout]\n\
           laser query facts <file.lsr>:<line> [--std-dir <dir>] [--json]\n\
           laser query layout <file.lsr> <Type> [--std-dir <dir>] [--json]\n\
           laser query checks <file.lsr> <fn> [--std-dir <dir>] [--json]\n\
           laser spec-lock <file.lsr> [--std-dir <dir>] [--json]\n\
           laser audit <file.lsr> [--std-dir <dir>] [--lean|--tier1-only] [--json]\n\n\
         Verification policy: `build`, `verify`, and `audit` require Lean 4 witness checking by default\n\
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
                | "--emit-abi"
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

pub(crate) fn load_module(path: &str) -> Result<(String, String), String> {
    let src = fs::read_to_string(path).map_err(|e| format!("failed to read `{path}`: {e}"))?;
    let name = Path::new(path)
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("module")
        .to_string();
    Ok((name, src))
}

fn cmd_check(args: &[String], json: bool) -> i32 {
    let Some(path) = first_positional(args) else {
        eprintln!("usage: laser check <file.lsr> [--std-dir <dir>] [--json]");
        return 2;
    };
    let std_dir = std_dir_arg(args);
    let t0 = Instant::now();
    let p = Path::new(path);
    if p.is_dir() || file_has_imports(p) {
        let mut prog = if p.is_dir() {
            match load_program_dir_with_std(p, std_dir.as_deref()) {
                Ok(pr) => pr,
                Err(e) => {
                    eprintln!("{e}");
                    return 2;
                }
            }
        } else {
            match load_program_from_disk_with_std(p, std_dir.as_deref()) {
                Ok(pr) => pr,
                Err(e) => {
                    eprintln!("{e}");
                    return 2;
                }
            }
        };
        let mut all_diags: Vec<(Option<String>, Diagnostic)> = prog
            .diagnostics
            .iter()
            .cloned()
            .map(|d| (None, d))
            .collect();
        let mut checks_deleted = 0u32;
        let mut checks_total = 0u32;
        for m in &mut prog.modules {
            let rep = verify_module(m);
            let vac = audit_spec_vacuity(m);
            checks_deleted += rep.functions.iter().map(|f| f.checks_deleted).sum::<u32>();
            checks_total += rep.functions.iter().map(|f| f.checks_total).sum::<u32>();
            for d in &m.diagnostics {
                all_diags.push((Some(m.source.clone()), d.clone()));
            }
            for d in vac {
                all_diags.push((Some(m.source.clone()), d));
            }
        }
        let elapsed_ms = t0.elapsed().as_secs_f64() * 1000.0;
        let ok = all_diags.iter().all(|(_, d)| d.severity != Severity::Error);
        if json {
            let dj: Vec<String> = all_diags
                .iter()
                .map(|(src_opt, d)| {
                    let (line, col) = src_opt
                        .as_deref()
                        .map(|s| byte_offset_to_line_col(s, d.span.start))
                        .unwrap_or((0, 0));
                    format!(
                        "{{\"code\":{},\"severity\":{},\"line\":{},\"col\":{},\"span\":[{},{}],\"message\":{},\"hint\":{}}}",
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
                "{{\"file\":{},\"modules\":{},\"ok\":{},\"elapsed_ms\":{:.3},\"checks_deleted\":{},\"checks_total\":{},\"diagnostics\":[{}]}}",
                jstr(path),
                prog.modules.len(),
                ok,
                elapsed_ms,
                checks_deleted,
                checks_total,
                dj.join(",")
            );
        } else {
            println!(
                "check {path} ({} modules): {} ({:.2} ms, {} diags, {checks_deleted}/{checks_total} checks deleted)",
                prog.modules.len(),
                if ok { "OK" } else { "FAILED" },
                elapsed_ms,
                all_diags.len(),
            );
            for (src_opt, d) in &all_diags {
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
    let (name, src) = match load_module(path) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("{e}");
            return 2;
        }
    };
    let mut m = elaborate_source(&name, &src);
    let rep = verify_module(&mut m);
    let vac = audit_spec_vacuity(&m);
    let elapsed_ms = t0.elapsed().as_secs_f64() * 1000.0;

    let mut all_diags = m.diagnostics.clone();
    all_diags.extend(vac);
    let ok = all_diags.iter().all(|d| d.severity != Severity::Error);

    if json {
        print_check_json(path, ok, elapsed_ms, &all_diags, &rep);
    } else {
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
                format_span_loc(Some(&src), d.span),
                d.message
            );
            if let Some(h) = &d.hint {
                println!("    hint: {h}");
            }
        }
    }
    if ok { 0 } else { 1 }
}

fn cmd_test(args: &[String], json: bool) -> i32 {
    if args.iter().any(|a| a == "--symbol-prefix" || a.starts_with("--symbol-prefix=")) {
        eprintln!("error: `--symbol-prefix` is only supported on `laser build` (not `laser test`)");
        return 2;
    }
    let Some(path) = first_positional(args) else {
        eprintln!("usage: laser test <file.lsr> [--std-dir <dir>] [--json]");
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
                    eprintln!("{}: [{}] {}", m.name, d.code, d.message);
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
        let m = elaborate_source(&name, &src);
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
    for (tf, _) in &test_fns {
        let mut pilot = if modules.len() > 1 {
            PilotState::new_program(&modules[entry_idx], &modules, 5_000_000)
        } else {
            PilotState::new(&modules[entry_idx], 5_000_000)
        };
        let out = pilot.eval_fn(tf, &mut []);
        let val = match out {
            ExecOutcome::Return(Val::Bool(b)) => Ok(if b { 1i64 } else { 0i64 }),
            ExecOutcome::Return(Val::Int(n)) => Ok(n as i64),
            other => Err(format!("{other:?}")),
        };
        pilot_results.push((tf.clone(), val));
    }

    // Build C driver calling every `test_*` function and printing `name status value`.
    let mut driver = String::from("\n#include <stdio.h>\n#include <stdint.h>\n#include <stdbool.h>\n");
    if modules.len() > 1 {
        for (tf, rty) in &test_fns {
            use std::fmt::Write as _;
            let c_ret = match rty {
                Ty::Scalar(ScalarTy::Bool) => "bool",
                Ty::Scalar(ScalarTy::I32) => "int32_t",
                _ => "uint32_t",
            };
            let _ = writeln!(driver, "extern uint32_t laser_{tf}({c_ret} *out_ret);");
        }
    }
    driver.push_str("int main(void) {\n");
    for (tf, rty) in &test_fns {
        use std::fmt::Write as _;
        match rty {
            Ty::Scalar(ScalarTy::Bool) => {
                let _ = writeln!(
                    driver,
                    "    {{ bool r = false; uint32_t st = laser_{tf}(&r); printf(\"{tf} %u %d\\n\", st, r ? 1 : 0); }}"
                );
            }
            Ty::Scalar(ScalarTy::I32) => {
                let _ = writeln!(
                    driver,
                    "    {{ int32_t r = 0; uint32_t st = laser_{tf}(&r); printf(\"{tf} %u %lld\\n\", st, (long long)r); }}"
                );
            }
            _ => {
                let _ = writeln!(
                    driver,
                    "    {{ uint32_t r = 0; uint32_t st = laser_{tf}(&r); printf(\"{tf} %u %lld\\n\", st, (long long)r); }}"
                );
            }
        }
    }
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

    for (i, (tf, pval)) in pilot_results.iter().enumerate() {
        let l1 = s1.lines().nth(i).unwrap_or("");
        let l2 = s2.lines().nth(i).unwrap_or("");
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
            if !json {
                println!("  FAIL {tf}: pilot={pval:?} arm1=`{l1}` arm2=`{l2}`");
            }
        }
    }
    let elapsed_ms = t0.elapsed().as_secs_f64() * 1000.0;
    if json {
        println!(
            "{{\"ok\":{},\"passed\":{},\"failed\":{},\"arms\":[\"native-o3\",\"native-asan-ubsan\",\"pilot\"],\"elapsed_ms\":{:.3}}}",
            failed == 0,
            passed,
            failed,
            elapsed_ms
        );
    } else {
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
    let formatted = match format_source(&src) {
        Ok(f) => f,
        Err(errs) => {
            for e in errs {
                eprintln!("[{}] {}", e.code, e.message);
            }
            return 1;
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
) {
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
        "{{\"file\":{},\"ok\":{},\"elapsed_ms\":{:.3},\"checks_deleted\":{},\"checks_total\":{},\"diagnostics\":[{}]}}",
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
            c => out.push(c),
        }
    }
    out.push('"');
    out
}
