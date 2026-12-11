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
use laser_pilot::{falsify_scalar_fn, ExecOutcome, PilotState, Val};
use laser_sunfish::SunfishCache;
use laser_syntax::format_source;
use laser_verify::{
    apply_lean_mask_fail_closed, audit_spec_vacuity, build_module_lsrw, compute_spec_lock,
    find_lean_check_bin, run_lean_check, verify_module,
};

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() || matches!(args[0].as_str(), "-h" | "--help" | "help") {
        print_help();
        return;
    }
    let json = args.iter().any(|a| a == "--json");
    let rc = match args[0].as_str() {
        "check" => cmd_check(&args[1..], json),
        "verify" => cmd_verify(&args[1..], json),
        "build" => cmd_build(&args[1..], json),
        "test" => cmd_test(&args[1..], json),
        "fmt" => cmd_fmt(&args[1..]),
        "query" => cmd_query(&args[1..], json),
        "spec-lock" => cmd_spec_lock(&args[1..], json),
        "audit" => cmd_audit(&args[1..], json),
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
        "laser v2 (Beam syntax + TypedIR + Octagon/Farkas + Pilot + C11 + Sunfish)\n\n\
         Usage:\n\
           laser check <file.lsr> [--std-dir <dir>] [--json]\n\
           laser verify <file.lsr> [--std-dir <dir>] [--lean] [--explain] [--json]\n\
           laser build <file.lsr|dir> [--std-dir <dir>] [--dev|--release] [--lean] [--emit-abi <dir>] [--static-lib <lib.a>] [--json]\n\
           laser test <file.lsr> [--std-dir <dir>] [--json]\n\
           laser fmt <file.lsr> [--check] [--stdout]\n\
           laser query facts <file.lsr>:<line> [--json]\n\
           laser query layout <file.lsr> <Type> [--json]\n\
           laser query checks <file.lsr> <fn> [--json]\n\
           laser spec-lock <file.lsr> [--json]\n\
           laser audit <file.lsr> [--json]"
    );
}

fn std_dir_arg(args: &[String]) -> Option<PathBuf> {
    args.windows(2)
        .find(|w| w[0] == "--std-dir")
        .map(|w| PathBuf::from(&w[1]))
}

fn first_positional(args: &[String]) -> Option<&str> {
    let mut skip_next = false;
    for a in args {
        if skip_next {
            skip_next = false;
            continue;
        }
        if matches!(
            a.as_str(),
            "--std-dir" | "--emit-abi" | "--emit-inline-header" | "--static-lib"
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

fn file_has_imports(path: &Path) -> bool {
    fs::read_to_string(path)
        .map(|s| s.lines().any(|l| l.trim_start().starts_with("use ")))
        .unwrap_or(false)
}

fn byte_offset_to_line_col(src: &str, byte_off: u32) -> (usize, usize) {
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

fn format_span_loc(src: Option<&str>, span: laser_syntax::Span) -> String {
    if let Some(s) = src {
        let (line, col) = byte_offset_to_line_col(s, span.start);
        format!("line {line}:{col} ({}..{})", span.start, span.end)
    } else {
        format!("{}..{}", span.start, span.end)
    }
}

fn load_module(path: &str) -> Result<(String, String), String> {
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

fn cmd_verify(args: &[String], json: bool) -> i32 {
    let Some(path) = first_positional(args) else {
        eprintln!("usage: laser verify <file.lsr> [--std-dir <dir>] [--explain] [--json]");
        return 2;
    };
    let std_dir = std_dir_arg(args);
    let explain = args.iter().any(|a| a == "--explain");
    let use_lean = args.iter().any(|a| a == "--lean");
    let t0 = Instant::now();
    let p = Path::new(path);
    let mut m = if file_has_imports(p) {
        let prog = match load_program_from_disk_with_std(p, std_dir.as_deref()) {
            Ok(pr) => pr,
            Err(e) => {
                eprintln!("{e}");
                return 2;
            }
        };
        let entry_stem = p.file_stem().and_then(|s| s.to_str()).unwrap_or("module");
        match prog.modules.into_iter().find(|m| m.name == entry_stem) {
            Some(em) => em,
            None => {
                eprintln!("entry module `{entry_stem}` not found");
                return 2;
            }
        }
    } else {
        let (name, src) = match load_module(path) {
            Ok(v) => v,
            Err(e) => {
                eprintln!("{e}");
                return 2;
            }
        };
        elaborate_source(&name, &src)
    };
    let rep = verify_module(&mut m);
    let vac = audit_spec_vacuity(&m);

    // Optional Phase-4 Lean 4 Edge-2 cutpoint witness verification (`laser verify --lean`, `LLP 0018.000 §1.3`).
    let lean_summary = if use_lean {
        let Some(lean_bin) = find_lean_check_bin() else {
            eprintln!("error: `laser-lean-check` binary not found (build via `cd lean/LaserCheck && lake build`)");
            return 2;
        };
        let (lsrw, total_sites) = build_module_lsrw(&m, "cli_ir", "cli_spec");
        let lsrw_tmp = env::temp_dir().join(format!("laser_cli_{}.lsrw", process::id()));
        if let Err(e) = fs::write(&lsrw_tmp, &lsrw) {
            eprintln!("failed to write temp .lsrw: {e}");
            return 2;
        }
        let lt0 = Instant::now();
        let mask = match run_lean_check(&lean_bin, &lsrw_tmp, total_sites, None) {
            Ok(mk) => mk,
            Err(e) => {
                let _ = fs::remove_file(&lsrw_tmp);
        if let Ok(dump_path) = env::var("LASER_DUMP_LSRW") {
            let _ = fs::write(dump_path, &lsrw);
        }
                eprintln!("{e}");
                return 1;
            }
        };
        let _ = fs::remove_file(&lsrw_tmp);
        if let Ok(dump_path) = env::var("LASER_DUMP_LSRW") {
            let _ = fs::write(dump_path, &lsrw);
        }
        if let Err(e) = apply_lean_mask_fail_closed(&mut m, &mask) {
            eprintln!("SiteId bijection error: {e}");
            return 1;
        }
        Some((mask, lt0.elapsed().as_secs_f64() * 1000.0))
    } else {
        None
    };

    let elapsed_ms = t0.elapsed().as_secs_f64() * 1000.0;

    // Falsify-first via Pilot on any function with residuals!
    let mut cex_notes = Vec::new();
    for f in &rep.functions {
        if !f.residuals.is_empty() {
            if let Some(cex) = falsify_scalar_fn(&m, &f.fn_name, 128) {
                cex_notes.push(cex);
            }
        }
    }

    let ok = !m.has_errors() && vac.is_empty() && rep.repair_queue.is_empty();
    if json {
        println!(
            "{{\"ok\":{},\"elapsed_ms\":{:.3},\"verified_fns\":{},\"total_fns\":{},\"errors\":{},\"warnings\":{},\"progress_score\":{:.4},\"repair_queue\":[{}],\"counterexamples\":{}}}",
            ok,
            elapsed_ms,
            rep.verified_fns,
            rep.functions.len(),
            rep.total_errors,
            rep.total_warnings,
            rep.progress_score(),
            rep.repair_queue
                .iter()
                .map(|r| format!(
                    "{{\"fn\":{},\"priority\":{},\"kind\":{},\"span\":[{},{}],\"detail\":{},\"hint\":{}}}",
                    jstr(&r.fn_name),
                    r.priority as u32,
                    jstr(r.kind),
                    r.span.start,
                    r.span.end,
                    jstr(&r.detail),
                    jstr(&r.hint),
                ))
                .collect::<Vec<_>>()
                .join(","),
            cex_notes.len()
        );
    } else {
        println!(
            "verify {path}: {} ({:.2} ms, verified {}/{} fns, score={:.3})",
            if ok { "PROVED" } else { "RESIDUALS" },
            elapsed_ms,
            rep.verified_fns,
            rep.functions.len(),
            rep.progress_score(),
        );
        for f in &rep.functions {
            println!(
                "  fn {}: {}/{} checks deleted, {} farkas certs, {} residuals",
                f.fn_name,
                f.checks_deleted,
                f.checks_total,
                f.farkas_certs,
                f.residuals.len()
            );
        }
        if let Some((ref lmask, lms)) = lean_summary {
            println!(
                "  LEAN VERIFIED ({:.2} ms, {}/{} sites Lean-certified, fail-closed mask applied)",
                lms, lmask.approved_sites, lmask.total_sites
            );
            if explain {
                for fm in &lmask.fn_masks {
                    let fname = m
                        .functions
                        .iter()
                        .find(|f| f.id.0 == fm.fn_id)
                        .map(|f| f.name.as_str())
                        .unwrap_or("?");
                    println!(
                        "    lean fn {fname} (id={}): cutpoints_ok={}, approved={}, certified_ens={:?}",
                        fm.fn_id,
                        fm.cutpoints_ok,
                        fm.approved_sites.len(),
                        fm.certified_ens
                    );
                }
            }
        }
        for d in &m.diagnostics {
            println!(
                "  [{}] {:?} {}: {}",
                d.code,
                d.severity,
                format_span_loc(Some(&m.source), d.span),
                d.message
            );
            if let Some(h) = &d.hint {
                println!("    hint: {h}");
            }
        }
        if explain {
            for (idx, r) in rep.repair_queue.iter().enumerate() {
                println!(
                    "  repair #{idx} [P{} {}] {} ({}): {}",
                    r.priority as u32,
                    r.kind,
                    r.fn_name,
                    format_span_loc(Some(&m.source), r.span),
                    r.detail
                );
                println!("    facts: {}", r.known_facts.join("; "));
                println!("    hint:  {}", r.hint);
            }
            for c in &cex_notes {
                println!(
                    "  FALSIFIED (confirmed bug via Pilot PBT) {}: inputs={:?} -> {:?}",
                    c.fn_name, c.inputs, c.trap
                );
            }
        }
    }
    if ok { 0 } else { 1 }
}

fn cmd_build(args: &[String], json: bool) -> i32 {
    let Some(path) = first_positional(args) else {
        eprintln!(
            "usage: laser build <file.lsr|dir> [--dev|--release] [--emit-abi <dir>] [--static-lib <lib.a>] [--json]"
        );
        return 2;
    };
    let release = args.iter().any(|a| a == "--release");
    let opt_flag = if release { "-O3" } else { "-O0" };
    let target_wasm32 = args.iter().any(|a| a == "--target=wasm32")
        || args.windows(2).any(|w| w[0] == "--target" && w[1] == "wasm32");
    let out_file = args
        .windows(2)
        .find(|w| w[0] == "-o" || w[0] == "--out")
        .map(|w| PathBuf::from(&w[1]));
    let use_lean = args.iter().any(|a| a == "--lean");
    let lean_bin = if use_lean {
        match find_lean_check_bin() {
            Some(b) => Some(b),
            None => {
                eprintln!("error: `laser-lean-check` binary not found (build via `cd lean/LaserCheck && lake build`)");
                return 2;
            }
        }
    } else {
        None
    };
    let emit_abi_dir = args
        .windows(2)
        .find(|w| w[0] == "--emit-abi")
        .map(|w| PathBuf::from(&w[1]));
    let emit_inline_hdr = args
        .windows(2)
        .find(|w| w[0] == "--emit-inline-header")
        .map(|w| PathBuf::from(&w[1]));
    let static_lib_out = args
        .windows(2)
        .find(|w| w[0] == "--static-lib")
        .map(|w| PathBuf::from(&w[1]));

    let t0 = Instant::now();
    let cache = match SunfishCache::open_default() {
        Ok(c) => c,
        Err(e) => {
            eprintln!("{e}");
            return 2;
        }
    };

    let std_dir = std_dir_arg(args);
    let p = Path::new(path);
    let is_multi = p.is_dir() || file_has_imports(p);
    if is_multi {
        return cmd_build_program(
            p,
            std_dir.as_deref(),
            &cache,
            opt_flag,
            emit_abi_dir,
            static_lib_out,
            lean_bin.as_deref(),
            json,
            t0,
        );
    }

    let (name, src) = match load_module(path) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("{e}");
            return 2;
        }
    };
    let mut m = elaborate_source(&name, &src);
    if m.has_errors() {
        for d in &m.diagnostics {
            eprintln!("[{}] {}", d.code, d.message);
        }
        return 1;
    }
    if target_wasm32 {
        let lean_info = if let Some(lb) = lean_bin.as_deref() {
            let (lsrw, total_sites) = build_module_lsrw(&m, "wasm_ir", "wasm_spec");
            let lsrw_tmp = env::temp_dir().join(format!("laser_wasm_{}.lsrw", process::id()));
            if let Err(e) = fs::write(&lsrw_tmp, &lsrw) {
                eprintln!("failed to write temp .lsrw: {e}");
                return 2;
            }
            let mask = match run_lean_check(lb, &lsrw_tmp, total_sites, None) {
                Ok(mk) => mk,
                Err(e) => {
                    let _ = fs::remove_file(&lsrw_tmp);
                    eprintln!("{e}");
                    return 1;
                }
            };
            let _ = fs::remove_file(&lsrw_tmp);
            if let Err(e) = apply_lean_mask_fail_closed(&mut m, &mask) {
                eprintln!("SiteId bijection error: {e}");
                return 1;
            }
            Some(mask)
        } else {
            let _ = verify_module(&mut m);
            None
        };
        let bundle = emit_module(
            &m,
            EmitOptions {
                force_all_checks: false,
                static_internal: false,
                header_inline: false,
                ..EmitOptions::default()
            },
        );
        let wasm_out = out_file.unwrap_or_else(|| PathBuf::from(format!("{name}.wasm")));
        match laser_emit_c::compile_c_to_wasm32(&bundle.c_source, &wasm_out, opt_flag, release) {
            Ok(nbytes) => {
                let elapsed_ms = t0.elapsed().as_secs_f64() * 1000.0;
                let lean_tag = lean_info
                    .as_ref()
                    .map(|mk| format!(", LEAN {}/{}", mk.approved_sites, mk.total_sites))
                    .unwrap_or_default();
                if json {
                    println!(
                        "{{\"ok\":true,\"target\":\"wasm32\",\"module\":{},\"opt\":{},\"wasm_bytes\":{nbytes},\"out\":{},\"elapsed_ms\":{:.3}}}",
                        jstr(&name),
                        jstr(opt_flag),
                        jstr(&wasm_out.display().to_string()),
                        elapsed_ms,
                    );
                } else {
                    println!(
                        "built {} (wasm32 freestanding, {opt_flag}, {nbytes} bytes, {:.2} ms, elided={}, emitted={}{lean_tag})\n  wasm: {}",
                        name,
                        elapsed_ms,
                        bundle.checks_elided,
                        bundle.checks_emitted,
                        wasm_out.display(),
                    );
                }
                return 0;
            }
            Err(e) => {
                eprintln!("{e}");
                return 1;
            }
        }
    }
    let (art, lean_info) = if let Some(lb) = lean_bin.as_deref() {
        match cache.build_module_object_lean(&mut m, &[], opt_flag, false, lb) {
            Ok((a, mk)) => (a, Some(mk)),
            Err(e) => {
                eprintln!("{e}");
                return 1;
            }
        }
    } else {
        match cache.build_module_object(&mut m, &[], opt_flag, false) {
            Ok(a) => (a, None),
            Err(e) => {
                eprintln!("{e}");
                return 1;
            }
        }
    };
    if let Some(lib_path) = &static_lib_out {
        if let Some(parent) = lib_path.parent() {
            if !parent.as_os_str().is_empty() {
                let _ = fs::create_dir_all(parent);
            }
        }
        let _ = fs::remove_file(lib_path);
        let status = Command::new("ar")
            .arg("rcsD")
            .arg(lib_path)
            .arg(&art.obj_path)
            .status();
        match status {
            Ok(st) if st.success() => {}
            Ok(st) => {
                eprintln!("ar rcsD failed ({st})");
                return 1;
            }
            Err(e) => {
                eprintln!("failed to spawn ar: {e}");
                return 1;
            }
        }
    }
    if let Some(hdr_path) = emit_inline_hdr {
        if art.cache_hit && lean_info.is_none() {
            let _ = verify_module(&mut m);
        }
        let bundle = emit_module(
            &m,
            EmitOptions {
                force_all_checks: false,
                static_internal: true,
                header_inline: true,
                ..EmitOptions::default()
            },
        );
        if let Some(parent) = hdr_path.parent() {
            if !parent.as_os_str().is_empty() {
                let _ = fs::create_dir_all(parent);
            }
        }
        let _ = fs::write(&hdr_path, &bundle.c_source);
    }
    if let Some(dir) = emit_abi_dir {
        if art.cache_hit && lean_info.is_none() {
            let _ = verify_module(&mut m);
        }
        let bundle = emit_module(&m, EmitOptions::default());
        let _ = fs::create_dir_all(&dir);
        let _ = fs::write(dir.join("laser_rt.h"), laser_emit_c::LASER_RT_H);
        let _ = fs::write(dir.join(format!("{name}.h")), &bundle.c_header);
        let _ = fs::write(dir.join(format!("{name}.rs")), &bundle.rust_ffi);
        let _ = fs::write(dir.join(format!("{name}.c")), &bundle.c_source);
    }
    let elapsed_ms = t0.elapsed().as_secs_f64() * 1000.0;
    if json {
        let lean_json = lean_info
            .as_ref()
            .map(|mk| format!(",\"lean_approved\":{},\"lean_total\":{}", mk.approved_sites, mk.total_sites))
            .unwrap_or_default();
        println!(
            "{{\"ok\":true,\"module\":{},\"opt\":{},\"cache_hit\":{},\"elapsed_ms\":{:.3},\"lsri_hash\":{},\"ir_hash\":{},\"obj_hash\":{},\"obj_path\":{},\"checks_elided\":{},\"checks_emitted\":{},\"cache_bytes\":{}{lean_json}}}",
            jstr(&art.module_name),
            jstr(opt_flag),
            art.cache_hit,
            elapsed_ms,
            jstr(&art.lsri_hash),
            jstr(&art.ir_hash),
            jstr(&art.obj_hash),
            jstr(&art.obj_path.display().to_string()),
            art.checks_elided,
            art.checks_emitted,
            cache.total_cache_bytes(),
        );
    } else {
        let lean_tag = lean_info
            .as_ref()
            .map(|mk| format!(", LEAN {}/{}", mk.approved_sites, mk.total_sites))
            .unwrap_or_default();
        println!(
            "built {} ({opt_flag}, {}, {:.2} ms, elided={}, emitted={}, cache={} KiB{lean_tag})\n  obj: {}",
            art.module_name,
            if art.cache_hit { "CAS HIT" } else { "compiled" },
            elapsed_ms,
            art.checks_elided,
            art.checks_emitted,
            cache.total_cache_bytes() / 1024,
            art.obj_path.display()
        );
    }
    0
}

fn cmd_build_program(
    entry_or_dir: &Path,
    std_dir: Option<&Path>,
    cache: &SunfishCache,
    opt_flag: &str,
    emit_abi_dir: Option<PathBuf>,
    static_lib_out: Option<PathBuf>,
    lean_bin: Option<&Path>,
    json: bool,
    t0: Instant,
) -> i32 {
    let mut prog = if entry_or_dir.is_dir() {
        match load_program_dir_with_std(entry_or_dir, std_dir) {
            Ok(p) => p,
            Err(e) => {
                eprintln!("{e}");
                return 2;
            }
        }
    } else {
        match load_program_from_disk_with_std(entry_or_dir, std_dir) {
            Ok(p) => p,
            Err(e) => {
                eprintln!("{e}");
                return 2;
            }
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
    let mut lean_approved_total = 0u32;
    let mut lean_sites_total = 0u32;
    let arts = if let Some(lb) = lean_bin {
        let mut lsri_map: std::collections::BTreeMap<String, String> = std::collections::BTreeMap::new();
        let mut out = Vec::with_capacity(prog.modules.len());
        for m in &mut prog.modules {
            let mut dep_hashes: Vec<(String, String)> = m
                .imported_fns
                .iter()
                .map(|im| im.module.clone())
                .collect::<std::collections::BTreeSet<_>>()
                .into_iter()
                .filter_map(|mp| lsri_map.get(&mp).map(|h| (mp, h.clone())))
                .collect();
            dep_hashes.sort();
            match cache.build_module_object_lean(m, &dep_hashes, opt_flag, false, lb) {
                Ok((a, mk)) => {
                    lsri_map.insert(m.name.clone(), a.lsri_hash.clone());
                    lean_approved_total += mk.approved_sites;
                    lean_sites_total += mk.total_sites;
                    out.push(a);
                }
                Err(e) => {
                    eprintln!("{e}");
                    return 1;
                }
            }
        }
        out
    } else {
        match cache.build_program(&mut prog, opt_flag, false) {
            Ok(a) => a,
            Err(e) => {
                eprintln!("{e}");
                return 1;
            }
        }
    };
    if let Some(lib_path) = &static_lib_out {
        if let Some(parent) = lib_path.parent() {
            if !parent.as_os_str().is_empty() {
                let _ = fs::create_dir_all(parent);
            }
        }
        let _ = fs::remove_file(lib_path);
        let mut cmd = Command::new("ar");
        cmd.arg("rcsD").arg(lib_path);
        for a in &arts {
            cmd.arg(&a.obj_path);
        }
        match cmd.status() {
            Ok(st) if st.success() => {}
            Ok(st) => {
                eprintln!("ar rcsD failed ({st})");
                return 1;
            }
            Err(e) => {
                eprintln!("failed to spawn ar: {e}");
                return 1;
            }
        }
    }
    if let Some(out_dir) = emit_abi_dir {
        let _ = fs::create_dir_all(&out_dir);
        let _ = fs::write(out_dir.join("laser_rt.h"), laser_emit_c::LASER_RT_H);
        for (m, a) in prog.modules.iter_mut().zip(arts.iter()) {
            if a.cache_hit && lean_bin.is_none() {
                let _ = verify_module(m);
            }
            let bundle = emit_module(m, EmitOptions::default());
            let _ = fs::write(out_dir.join(format!("{}.h", m.name)), &bundle.c_header);
            let _ = fs::write(out_dir.join(format!("{}.rs", m.name)), &bundle.rust_ffi);
            let _ = fs::write(out_dir.join(format!("{}.c", m.name)), &bundle.c_source);
        }
    }
    let elapsed_ms = t0.elapsed().as_secs_f64() * 1000.0;
    let hits = arts.iter().filter(|a| a.cache_hit).count();
    let elided: u32 = arts.iter().map(|a| a.checks_elided).sum();
    let emitted: u32 = arts.iter().map(|a| a.checks_emitted).sum();
    if json {
        let lean_json = if lean_bin.is_some() {
            format!(",\"lean_approved\":{lean_approved_total},\"lean_total\":{lean_sites_total}")
        } else {
            String::new()
        };
        println!(
            "{{\"ok\":true,\"modules\":{},\"cache_hits\":{},\"opt\":{},\"elapsed_ms\":{:.3},\"checks_elided\":{},\"checks_emitted\":{},\"cache_bytes\":{}{lean_json}}}",
            arts.len(),
            hits,
            jstr(opt_flag),
            elapsed_ms,
            elided,
            emitted,
            cache.total_cache_bytes(),
        );
    } else {
        let lean_tag = if lean_bin.is_some() {
            format!(", LEAN {lean_approved_total}/{lean_sites_total}")
        } else {
            String::new()
        };
        println!(
            "built {} modules ({opt_flag}, {hits}/{} CAS hits, {:.2} ms, elided={elided}, emitted={emitted}, cache={} KiB{lean_tag})",
            arts.len(),
            arts.len(),
            elapsed_ms,
            cache.total_cache_bytes() / 1024,
        );
        for a in &arts {
            println!(
                "  {}: {} (lsri={}.., elided={}, emitted={})",
                a.module_name,
                if a.cache_hit { "CAS HIT" } else { "compiled" },
                &a.lsri_hash[..12],
                a.checks_elided,
                a.checks_emitted,
            );
        }
    }
    0
}

/// 3-arm differential test runner (`Native -O3` == `Native ASan/UBSan` == `Pilot`) over every
/// zero-arg `test_*` function returning a scalar integer or `bool` (single- or multi-module!).
fn cmd_test(args: &[String], json: bool) -> i32 {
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

fn cmd_query(args: &[String], json: bool) -> i32 {
    if args.len() < 2 {
        eprintln!("usage: laser query <facts|layout|checks> ...");
        return 2;
    }
    match args[0].as_str() {
        "facts" => {
            let spec = &args[1];
            let (path, line_num) = match spec.rsplit_once(':') {
                Some((p, l)) => (p, l.parse::<u32>().unwrap_or(1)),
                None => (spec.as_str(), 1),
            };
            let Ok((name, src)) = load_module(path) else {
                eprintln!("failed to read `{path}`");
                return 2;
            };
            let mut m = elaborate_source(&name, &src);
            let rep = verify_module(&mut m);
            let mut found = Vec::new();
            for f in &rep.functions {
                if let Some(facts) = f.facts_by_line.get(&line_num) {
                    found.push((f.fn_name.clone(), facts.clone()));
                }
            }
            if json {
                println!(
                    "{{\"file\":{},\"line\":{},\"functions\":[{}]}}",
                    jstr(path),
                    line_num,
                    found
                        .iter()
                        .map(|(fnm, fs)| format!(
                            "{{\"fn\":{},\"facts\":[{}]}}",
                            jstr(fnm),
                            fs.iter().map(|s| jstr(s)).collect::<Vec<_>>().join(",")
                        ))
                        .collect::<Vec<_>>()
                        .join(",")
                );
            } else {
                for (fnm, fs) in found {
                    println!("{fnm} @ line {line_num}: {}", fs.join("; "));
                }
            }
            0
        }
        "layout" => {
            if args.len() < 3 {
                eprintln!("usage: laser query layout <file.lsr> <Type>");
                return 2;
            }
            let Ok((name, src)) = load_module(&args[1]) else {
                return 2;
            };
            let m = elaborate_source(&name, &src);
            let target = &args[2];
            let Some(r) = m.records.iter().find(|r| r.name == *target) else {
                eprintln!("record `{target}` not found");
                return 1;
            };
            if json {
                let fjson: Vec<String> = r
                    .fields
                    .iter()
                    .map(|f| {
                        format!(
                            "{{\"name\":{},\"offset\":{},\"size\":{},\"align\":{}}}",
                            jstr(&f.name),
                            f.offset,
                            f.size,
                            f.align
                        )
                    })
                    .collect();
                println!(
                    "{{\"name\":{},\"layout\":{},\"size\":{},\"align\":{},\"fields\":[{}]}}",
                    jstr(&r.name),
                    jstr(&format!("{:?}", r.layout_kind)),
                    r.size,
                    r.align,
                    fjson.join(",")
                );
            } else {
                println!(
                    "{} ({:?}): sizeof={} align={}",
                    r.name, r.layout_kind, r.size, r.align
                );
                for f in &r.fields {
                    println!("  +{:3} {:16} size={} align={}", f.offset, f.name, f.size, f.align);
                }
            }
            0
        }
        "checks" => {
            if args.len() < 3 {
                eprintln!("usage: laser query checks <file.lsr> <fn>");
                return 2;
            }
            let Ok((name, src)) = load_module(&args[1]) else {
                return 2;
            };
            let mut m = elaborate_source(&name, &src);
            let rep = verify_module(&mut m);
            let Some(fr) = rep.functions.iter().find(|f| f.fn_name == args[2]) else {
                eprintln!("function `{}` not found", args[2]);
                return 1;
            };
            if json {
                println!(
                    "{{\"fn\":{},\"checks_total\":{},\"checks_deleted\":{},\"residual_count\":{},\"farkas_certs\":{}}}",
                    jstr(&fr.fn_name),
                    fr.checks_total,
                    fr.checks_deleted,
                    fr.residuals.len(),
                    fr.farkas_certs
                );
            } else {
                println!(
                    "{}: {}/{} checks deleted ({} residuals, {} Farkas certs)",
                    fr.fn_name,
                    fr.checks_deleted,
                    fr.checks_total,
                    fr.residuals.len(),
                    fr.farkas_certs
                );
            }
            0
        }
        _ => 2,
    }
}

fn cmd_spec_lock(args: &[String], json: bool) -> i32 {
    let Some(path) = first_positional(args) else {
        eprintln!("usage: laser spec-lock <file.lsr> [--json]");
        return 2;
    };
    let Ok((name, src)) = load_module(path) else {
        return 2;
    };
    let m = elaborate_source(&name, &src);
    let locks = compute_spec_lock(&m);
    if json {
        let entries: Vec<String> = locks
            .iter()
            .map(|(k, v)| format!("{}:{}", jstr(k), jstr(v)))
            .collect();
        println!("{{\"file\":{},\"spec_locks\":{{{}}}}}", jstr(path), entries.join(","));
    } else {
        for (k, v) in locks {
            println!("{k}: {v}");
        }
    }
    0
}

fn cmd_audit(args: &[String], json: bool) -> i32 {
    let Some(path) = first_positional(args) else {
        eprintln!("usage: laser audit <file.lsr> [--lean] [--json]");
        return 2;
    };
    let use_lean = args.iter().any(|a| a == "--lean");
    let Ok((name, src)) = load_module(path) else {
        return 2;
    };
    let mut m = elaborate_source(&name, &src);
    let rep = verify_module(&mut m);
    let vac = audit_spec_vacuity(&m);
    let lean_mask = if use_lean {
        let Some(lean_bin) = find_lean_check_bin() else {
            eprintln!("error: `laser-lean-check` binary not found");
            return 2;
        };
        let (lsrw, total_sites) = build_module_lsrw(&m, "audit_ir", "audit_spec");
        let tmp = env::temp_dir().join(format!("laser_audit_{}.lsrw", process::id()));
        let _ = fs::write(&tmp, &lsrw);
        let mk = run_lean_check(&lean_bin, &tmp, total_sites, None).ok();
        let _ = fs::remove_file(&tmp);
        mk
    } else {
        None
    };
    let raw_fns: Vec<&str> = m
        .functions
        .iter()
        .filter(|f| f.facets.raw)
        .map(|f| f.name.as_str())
        .collect();
    let total_checks: u32 = rep.functions.iter().map(|f| f.checks_total).sum();
    let deleted_checks: u32 = rep.functions.iter().map(|f| f.checks_deleted).sum();
    let edge2_label = if let Some(ref mk) = lean_mask {
        format!(
            "Lean4-Verified-Cutpoint-Checker (0 sorry, {}/{} sites Lean-certified; TCB: CheckIr serializer + Lean kernel/leanc)",
            mk.approved_sites, mk.total_sites
        )
    } else {
        "Tier1-Octagon+Farkas (pass --lean for Lean 4 cutpoint witness checking)".to_string()
    };
    if json {
        println!(
            "{{\"module\":{},\"functions\":{},\"raw_functions\":[{}],\"checks_deleted\":{},\"checks_total\":{},\"vacuous_specs\":{},\"tcb\":{{\"edge1\":\"CST+Tier0\",\"edge2\":{},\"edge3\":\"C11-emitter (3-arm matrix + 4800-exec fuzz + Sunfish provenance)\",\"edge4\":\"Clang-fno-strict-aliasing\",\"edge5\":\"both-side-raw-counted\"}}}}",
            jstr(&m.name),
            m.functions.len(),
            raw_fns.iter().map(|s| jstr(s)).collect::<Vec<_>>().join(","),
            deleted_checks,
            total_checks,
            vac.len(),
            jstr(&edge2_label),
        );
    } else {
        println!("Laser v2 Audit Report — `{}`", m.name);
        println!("  Functions:      {}", m.functions.len());
        println!("  Raw functions:  {} ({:?})", raw_fns.len(), raw_fns);
        println!("  Tier-1 checks:  {deleted_checks}/{total_checks} deleted automatically");
        if let Some(ref mk) = lean_mask {
            println!(
                "  Lean Edge-2:    {}/{} sites Lean-certified (fail-closed mask)",
                mk.approved_sites, mk.total_sites
            );
        }
        println!("  Vacuous specs:  {}", vac.len());
        println!("  5-Edge TCB Ledger (Phase 4):");
        println!("    Edge 1 (Source->IR):    CST + Laws 1-6 + Hazelnut holes + Pilot");
        println!("    Edge 2 (IR->Safety):    {edge2_label}");
        println!("    Edge 3 (IR->C11):       3-arm Edge-3 matrix + 4,800-exec fuzz + deletion-soundness oracle");
        println!("    Edge 4 (C11->Machine):  TRUSTED Clang (-ffp-contract=off -fno-fast-math) + Sunfish CAS");
        println!("    Edge 5 (Seam/raw):      {} raw functions itemized", raw_fns.len());
    }
    if vac.is_empty() && !m.has_errors() { 0 } else { 1 }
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

fn jstr(s: &str) -> String {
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
