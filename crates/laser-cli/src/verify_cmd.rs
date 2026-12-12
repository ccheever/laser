//! `laser verify`, `laser query`, `laser spec-lock`, and `laser audit` subcommands
//! (`LLP 0020.000 §1.1`, hardened for multi-file imports & fail-closed `--lean` in
//! `LLP 0032.000` Step 17.3). Split out of `main.rs` to stay cleanly under 1,050 LOC.
//!
//! @ref LLP 0032.000#1-summary — Step 17.3 uniform fail-closed CLI & multi-file queries

use std::env;
use std::fs;
use std::path::Path;
use std::process;
use std::time::Instant;

use laser_ir::{elaborate_source, load_program_from_disk_with_std, IrModule};
use laser_pilot::falsify_scalar_fn;
use laser_verify::{
    apply_lean_mask_fail_closed, audit_spec_vacuity, build_module_lsrw,
    build_module_lsrw_with_diags, compute_spec_lock, evaluate_post_mask_certify_strict,
    find_lean_check_bin, reconcile_lean_residuals, run_lean_check, verify_module,
};

use crate::{
    file_has_imports, first_positional, format_span_loc, jstr, load_module, std_dir_arg,
};

/// Shared fail-closed single-file OR multi-file program loader (`LLP 0034.000` Step 19.0).
/// Returns `(entry_module, dep_modules_topo, dep_error_messages)` so `verify` and `audit`
/// verify EVERY dependency module instead of trusting unverified `.lsri` `certify:` claims!
fn load_program_with_entry(
    path: &str,
    std_dir: Option<&Path>,
) -> Result<(IrModule, Vec<IrModule>, Vec<String>), String> {
    let p = Path::new(path);
    if file_has_imports(p) {
        let prog = load_program_from_disk_with_std(p, std_dir)?;
        let entry_stem = p.file_stem().and_then(|s| s.to_str()).unwrap_or("module");
        let mut dep_errors = Vec::new();
        for d in &prog.diagnostics {
            if d.severity == laser_ir::Severity::Error {
                dep_errors.push(format!("[{}] {}", d.code, d.message));
            }
        }
        let mut entry = None;
        let mut deps = Vec::new();
        for dm in prog.modules {
            if dm.name == entry_stem {
                entry = Some(dm);
            } else {
                for d in &dm.diagnostics {
                    if d.severity == laser_ir::Severity::Error {
                        dep_errors.push(format!("{}: [{}] {}", dm.name, d.code, d.message));
                    }
                }
                deps.push(dm);
            }
        }
        let em = entry.ok_or_else(|| format!("entry module `{entry_stem}` not found"))?;
        Ok((em, deps, dep_errors))
    } else {
        let (name, src) = load_module(path)?;
        Ok((elaborate_source(&name, &src), Vec::new(), Vec::new()))
    }
}

fn load_entry_module(
    path: &str,
    std_dir: Option<&Path>,
) -> Result<(IrModule, Vec<String>), String> {
    let (em, _deps, dep_errors) = load_program_with_entry(path, std_dir)?;
    Ok((em, dep_errors))
}

/// Verify every imported dependency module (Tier-1 + optional Lean 4 fail-closed mask) so
/// multi-file `verify` / `audit` NEVER trust unverified `certify:` declarations from imports
/// (`LLP 0034.000` Step 19.0 / Neon #4).
fn verify_dependency_modules(
    deps: &mut [IrModule],
    lean_bin: Option<&Path>,
    dep_errors: &mut Vec<String>,
) -> Result<(), (i32, String)> {
    for (idx, dm) in deps.iter_mut().enumerate() {
        let drep = verify_module(dm);
        let dvac = audit_spec_vacuity(dm);
        for v in &dvac {
            dep_errors.push(format!("{}: [{}] {}", dm.name, v.code, v.message));
        }
        if let Some(lb) = lean_bin {
            let (lsrw, total_sites) = build_module_lsrw(dm, "dep_ir", "dep_spec");
            let lsrw_tmp = env::temp_dir().join(format!(
                "laser_cli_dep_{}_{}.lsrw",
                process::id(),
                idx
            ));
            fs::write(&lsrw_tmp, &lsrw)
                .map_err(|e| (2, format!("failed to write temp dep .lsrw: {e}")))?;
            let mask = run_lean_check(lb, &lsrw_tmp, total_sites, None).map_err(|e| {
                let _ = fs::remove_file(&lsrw_tmp);
                (1, format!("dependency `{}`: {e}", dm.name))
            })?;
            let _ = fs::remove_file(&lsrw_tmp);
            apply_lean_mask_fail_closed(dm, &mask)
                .map_err(|e| (1, format!("dependency `{}` SiteId bijection error: {e}", dm.name)))?;
            if !evaluate_post_mask_certify_strict(dm, &mask) {
                dep_errors.push(format!(
                    "{}: Lean certify/cutpoint gate failed ({}/{} sites Lean-certified)",
                    dm.name, mask.approved_sites, mask.total_sites
                ));
            }
        } else if !drep.certify_ok {
            dep_errors.push(format!(
                "{}: Tier-1 certify gate failed ({} residual(s))",
                dm.name,
                drep.repair_queue.len()
            ));
        }
    }
    Ok(())
}

pub(crate) fn cmd_verify(args: &[String], json: bool) -> i32 {
    let Some(path) = first_positional(args) else {
        eprintln!("usage: laser verify <file.lsr> [--std-dir <dir>] [--lean|--tier1-only] [--explain] [--json]");
        return 2;
    };
    let std_dir = std_dir_arg(args);
    let explain = args.iter().any(|a| a == "--explain");
    let explicit_lean = args.iter().any(|a| a == "--lean");
    let tier1_only = args.iter().any(|a| a == "--tier1-only");
    if explicit_lean && tier1_only {
        eprintln!("error: `--lean` and `--tier1-only` are mutually exclusive");
        return 2;
    }
    // Unconditional Default-Lean Authority (`LLP 0034.000` Step 19.0)
    let use_lean = !tier1_only;
    let lean_bin = if use_lean {
        match find_lean_check_bin() {
            Some(b) => Some(b),
            None => {
                eprintln!("error: `laser-lean-check` binary not found (build via `cd lean/LaserCheck && lake build`, or pass `--tier1-only`)");
                return 2;
            }
        }
    } else {
        None
    };
    let t0 = Instant::now();
    let (mut m, mut deps, mut dep_errors) = match load_program_with_entry(path, std_dir.as_deref()) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("{e}");
            return 2;
        }
    };
    if let Err((rc, msg)) = verify_dependency_modules(&mut deps, lean_bin.as_deref(), &mut dep_errors) {
        eprintln!("{msg}");
        return rc;
    }
    let rep = verify_module(&mut m);
    let vac = audit_spec_vacuity(&m);

    // Lean 4 Edge-2 cutpoint witness verification (default ON unless `--tier1-only`).
    let lean_summary = if let Some(ref lb) = lean_bin {
        let (lsrw, total_sites, diag_table) =
            build_module_lsrw_with_diags(&m, "cli_ir", "cli_spec");
        let lsrw_tmp = env::temp_dir().join(format!("laser_cli_{}.lsrw", process::id()));
        if let Err(e) = fs::write(&lsrw_tmp, &lsrw) {
            eprintln!("failed to write temp .lsrw: {e}");
            return 2;
        }
        let lt0 = Instant::now();
        let mask = match run_lean_check(lb, &lsrw_tmp, total_sites, None) {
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
        let lean_residuals = reconcile_lean_residuals(&m, &diag_table, &mask);
        let lean_certify_ok = evaluate_post_mask_certify_strict(&m, &mask);
        Some((
            mask,
            lean_residuals,
            lean_certify_ok,
            lt0.elapsed().as_secs_f64() * 1000.0,
        ))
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

    // Fail-closed gate (`LLP 0034.000` Step 19.0 / Grok Q1 + Neon #1/#4):
    // In default Lean mode, Lean post-mask certification + cutpoints + dep verification are the
    // authority (matching `laser build` exactly: e.g. `certify: bounds_eliminated` with an
    // intentional non-bounds arithmetic check passes consistently across `verify`, `audit`, and
    // `build`!). In `--tier1-only` mode, Tier-1 `rep.certify_ok` + `rep.repair_queue` apply.
    let vmode = if use_lean { "lean4" } else { "tier1-only" };
    let (certify_ok_final, ok) = if let Some((_, _, lcert, _)) = lean_summary {
        let cert_ok = dep_errors.is_empty() && lcert;
        let all_ok = dep_errors.is_empty() && !m.has_errors() && vac.is_empty() && lcert;
        (cert_ok, all_ok)
    } else {
        let cert_ok = dep_errors.is_empty() && rep.certify_ok;
        let all_ok = dep_errors.is_empty()
            && !m.has_errors()
            && vac.is_empty()
            && rep.repair_queue.is_empty()
            && rep.certify_ok;
        (cert_ok, all_ok)
    };
    if json {
        let lean_json = if let Some((ref lmask, ref lres, lcert, lms)) = lean_summary {
            let lr_items: Vec<String> = lres
                .iter()
                .map(|r| {
                    let loc = format_span_loc(Some(&m.source), r.span);
                    let site_json = match r.site_id {
                        Some(sid) => sid.to_string(),
                        None => "null".to_string(),
                    };
                    format!(
                        "{{\"fn\":{},\"loc\":{},\"span\":[{},{}],\"site_id\":{},\"site_kind\":{},\"reason_code\":{},\"detail\":{},\"hint\":{}}}",
                        jstr(&r.fn_name),
                        jstr(&loc),
                        r.span.start,
                        r.span.end,
                        site_json,
                        jstr(r.site_kind),
                        jstr(r.reason.code()),
                        jstr(&r.detail),
                        jstr(&r.hint),
                    )
                })
                .collect();
            format!(
                ",\"lean_ms\":{:.3},\"lean_approved_sites\":{},\"lean_total_sites\":{},\"lean_certify_ok\":{},\"lean_residuals\":[{}]",
                lms,
                lmask.approved_sites,
                lmask.total_sites,
                lcert,
                lr_items.join(","),
            )
        } else {
            String::new()
        };
        println!(
            "{{\"ok\":{},\"certify_ok\":{},\"verification_mode\":{},\"elapsed_ms\":{:.3},\"verified_fns\":{},\"total_fns\":{},\"errors\":{},\"warnings\":{},\"progress_score\":{:.4},\"repair_queue\":[{}],\"counterexamples\":{}{}}}",
            ok,
            certify_ok_final,
            jstr(vmode),
            elapsed_ms,
            rep.verified_fns,
            rep.functions.len(),
            rep.total_errors + dep_errors.len() as u32,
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
            cex_notes.len(),
            lean_json,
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
        for de in &dep_errors {
            println!("  dependency error: {de}");
        }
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
        if let Some((ref lmask, ref lres, lcert, lms)) = lean_summary {
            println!(
                "  LEAN {} ({:.2} ms, {}/{} sites Lean-certified, fail-closed mask applied)",
                if lcert { "VERIFIED" } else { "CERTIFY_FAILED" },
                lms,
                lmask.approved_sites,
                lmask.total_sites
            );
            for lr in lres {
                let loc = format_span_loc(Some(&m.source), lr.span);
                let sid_s = lr
                    .site_id
                    .map(|s| format!(" site #{s}"))
                    .unwrap_or_default();
                println!(
                    "    [{}] {} ({}){} [{}]: {}",
                    lr.reason.code(),
                    lr.fn_name,
                    loc,
                    sid_s,
                    lr.site_kind,
                    lr.detail
                );
                if !lr.hint.is_empty() {
                    println!("      hint: {}", lr.hint);
                }
            }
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

fn query_positionals(args: &[String]) -> Vec<&str> {
    let mut out = Vec::new();
    let mut skip_next = false;
    for a in args {
        if skip_next {
            skip_next = false;
            continue;
        }
        if a == "--std-dir" {
            skip_next = true;
            continue;
        }
        if !a.starts_with('-') {
            out.push(a.as_str());
        }
    }
    out
}

pub(crate) fn cmd_query(args: &[String], json: bool) -> i32 {
    if args.len() < 2 {
        eprintln!("usage: laser query <facts|layout|checks> ... [--std-dir <dir>] [--json]");
        return 2;
    }
    let std_dir = std_dir_arg(args);
    let pos = query_positionals(&args[1..]);
    match args[0].as_str() {
        "facts" => {
            let Some(&spec) = pos.first() else {
                eprintln!("usage: laser query facts <file.lsr>:<line> [--std-dir <dir>] [--json]");
                return 2;
            };
            let (path, line_num) = match spec.rsplit_once(':') {
                Some((p, l)) => (p, l.parse::<u32>().unwrap_or(1)),
                None => (spec, 1),
            };
            let (mut m, dep_errors) = match load_entry_module(path, std_dir.as_deref()) {
                Ok(v) => v,
                Err(e) => {
                    eprintln!("{e}");
                    return 2;
                }
            };
            if !dep_errors.is_empty() {
                for de in &dep_errors {
                    eprintln!("dependency error: {de}");
                }
                return 1;
            }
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
            if pos.len() < 2 {
                eprintln!("usage: laser query layout <file.lsr> <Type> [--std-dir <dir>] [--json]");
                return 2;
            }
            let (m, dep_errors) = match load_entry_module(pos[0], std_dir.as_deref()) {
                Ok(v) => v,
                Err(e) => {
                    eprintln!("{e}");
                    return 2;
                }
            };
            if !dep_errors.is_empty() {
                for de in &dep_errors {
                    eprintln!("dependency error: {de}");
                }
                return 1;
            }
            let target = pos[1];
            if let Some(r) = m.records.iter().find(|r| r.name == target) {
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
                        "{{\"kind\":\"record\",\"name\":{},\"layout\":{},\"ownership\":{},\"size\":{},\"align\":{},\"fields\":[{}]}}",
                        jstr(&r.name),
                        jstr(&format!("{:?}", r.layout_kind)),
                        jstr(&format!("{:?}", r.ownership)),
                        r.size,
                        r.align,
                        fjson.join(",")
                    );
                } else {
                    println!(
                        "record {} ({:?}, {:?}): sizeof={} align={}",
                        r.name, r.layout_kind, r.ownership, r.size, r.align
                    );
                    for f in &r.fields {
                        println!(
                            "  +{:3} {:16} size={} align={}",
                            f.offset, f.name, f.size, f.align
                        );
                    }
                }
                return 0;
            }
            if let Some(s) = m.sums.iter().find(|s| s.name == target) {
                if json {
                    let vjson: Vec<String> = s
                        .variants
                        .iter()
                        .map(|v| {
                            format!(
                                "{{\"tag\":{},\"name\":{},\"fields\":{}}}",
                                v.tag,
                                jstr(&v.name),
                                v.fields.len()
                            )
                        })
                        .collect();
                    println!(
                        "{{\"kind\":\"sum\",\"name\":{},\"ownership\":{},\"size\":{},\"align\":{},\"variants\":[{}]}}",
                        jstr(&s.name),
                        jstr(&format!("{:?}", s.ownership)),
                        s.size,
                        s.align,
                        vjson.join(",")
                    );
                } else {
                    println!(
                        "sum {} ({:?}): sizeof={} align={}",
                        s.name, s.ownership, s.size, s.align
                    );
                    for v in &s.variants {
                        println!("  tag={:<3} {:16} ({} field(s))", v.tag, v.name, v.fields.len());
                    }
                }
                return 0;
            }
            eprintln!("type `{target}` not found in records or sums");
            1
        }
        "checks" => {
            if pos.len() < 2 {
                eprintln!("usage: laser query checks <file.lsr> <fn> [--std-dir <dir>] [--json]");
                return 2;
            }
            let (mut m, dep_errors) = match load_entry_module(pos[0], std_dir.as_deref()) {
                Ok(v) => v,
                Err(e) => {
                    eprintln!("{e}");
                    return 2;
                }
            };
            if !dep_errors.is_empty() {
                for de in &dep_errors {
                    eprintln!("dependency error: {de}");
                }
                return 1;
            }
            let rep = verify_module(&mut m);
            let Some(fr) = rep.functions.iter().find(|f| f.fn_name == pos[1]) else {
                eprintln!("function `{}` not found", pos[1]);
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

pub(crate) fn cmd_spec_lock(args: &[String], json: bool) -> i32 {
    let Some(path) = first_positional(args) else {
        eprintln!("usage: laser spec-lock <file.lsr> [--std-dir <dir>] [--json]");
        return 2;
    };
    let std_dir = std_dir_arg(args);
    let (m, dep_errors) = match load_entry_module(path, std_dir.as_deref()) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("{e}");
            return 2;
        }
    };
    if !dep_errors.is_empty() {
        for de in &dep_errors {
            eprintln!("dependency error: {de}");
        }
        return 1;
    }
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

pub(crate) fn cmd_audit(args: &[String], json: bool) -> i32 {
    let Some(path) = first_positional(args) else {
        eprintln!("usage: laser audit <file.lsr> [--std-dir <dir>] [--lean|--tier1-only] [--json]");
        return 2;
    };
    let std_dir = std_dir_arg(args);
    let explicit_lean = args.iter().any(|a| a == "--lean");
    let tier1_only = args.iter().any(|a| a == "--tier1-only");
    if explicit_lean && tier1_only {
        eprintln!("error: `--lean` and `--tier1-only` are mutually exclusive");
        return 2;
    }
    let use_lean = !tier1_only;
    let lean_bin = if use_lean {
        match find_lean_check_bin() {
            Some(b) => Some(b),
            None => {
                eprintln!("error: `laser-lean-check` binary not found (build via `cd lean/LaserCheck && lake build`, or pass `--tier1-only`)");
                return 2;
            }
        }
    } else {
        None
    };
    let (mut m, mut deps, mut dep_errors) = match load_program_with_entry(path, std_dir.as_deref()) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("{e}");
            return 2;
        }
    };
    if let Err((rc, msg)) = verify_dependency_modules(&mut deps, lean_bin.as_deref(), &mut dep_errors) {
        eprintln!("{msg}");
        return rc;
    }
    let rep = verify_module(&mut m);
    let vac = audit_spec_vacuity(&m);
    let (lean_mask, lean_cert_ok) = if let Some(ref lb) = lean_bin {
        let (lsrw, total_sites) = build_module_lsrw(&m, "audit_ir", "audit_spec");
        let tmp = env::temp_dir().join(format!("laser_audit_{}.lsrw", process::id()));
        if let Err(e) = fs::write(&tmp, &lsrw) {
            eprintln!("failed to write temp .lsrw: {e}");
            return 2;
        }
        let mk = match run_lean_check(lb, &tmp, total_sites, None) {
            Ok(mk) => mk,
            Err(e) => {
                let _ = fs::remove_file(&tmp);
                eprintln!("{e}");
                return 1;
            }
        };
        let _ = fs::remove_file(&tmp);
        if let Err(e) = apply_lean_mask_fail_closed(&mut m, &mk) {
            eprintln!("SiteId bijection error: {e}");
            return 1;
        }
        let lcert = evaluate_post_mask_certify_strict(&m, &mk);
        (Some(mk), lcert)
    } else {
        (None, true)
    };
    let raw_fns: Vec<&str> = m
        .functions
        .iter()
        .filter(|f| f.facets.raw)
        .map(|f| f.name.as_str())
        .collect();
    let total_checks: u32 = rep.functions.iter().map(|f| f.checks_total).sum();
    let deleted_checks: u32 = rep.functions.iter().map(|f| f.checks_deleted).sum();
    let vmode = if use_lean { "lean4" } else { "tier1-only" };
    let edge2_label = if let Some(ref mk) = lean_mask {
        format!(
            "Lean4-Verified-Cutpoint-Checker (0 sorry, {}/{} sites Lean-certified; TCB: CheckIr serializer + Lean kernel/leanc)",
            mk.approved_sites, mk.total_sites
        )
    } else {
        "Tier1-Octagon+Farkas (UNVERIFIED --tier1-only)".to_string()
    };
    let cert_ok_final = if lean_mask.is_some() {
        dep_errors.is_empty() && lean_cert_ok
    } else {
        dep_errors.is_empty() && rep.certify_ok
    };
    let ok = dep_errors.is_empty()
        && vac.is_empty()
        && !m.has_errors()
        && cert_ok_final;
    if json {
        println!(
            "{{\"ok\":{},\"module\":{},\"verification_mode\":{},\"functions\":{},\"raw_functions\":[{}],\"checks_deleted\":{},\"checks_total\":{},\"vacuous_specs\":{},\"certify_ok\":{},\"tcb\":{{\"edge1\":\"CST+Tier0\",\"edge2\":{},\"edge3\":\"C11-emitter (3-arm matrix + 4800-exec fuzz + Sunfish provenance)\",\"edge4\":\"Clang-fno-strict-aliasing\",\"edge5\":\"both-side-raw-counted\"}}}}",
            ok,
            jstr(&m.name),
            jstr(vmode),
            m.functions.len(),
            raw_fns.iter().map(|s| jstr(s)).collect::<Vec<_>>().join(","),
            deleted_checks,
            total_checks,
            vac.len(),
            cert_ok_final,
            jstr(&edge2_label),
        );
    } else {
        println!("Laser v2 Audit Report — `{}`", m.name);
        for de in &dep_errors {
            println!("  Dependency err: {de}");
        }
        println!("  Functions:      {}", m.functions.len());
        println!("  Raw functions:  {} ({:?})", raw_fns.len(), raw_fns);
        println!("  Tier-1 checks:  {deleted_checks}/{total_checks} deleted automatically");
        if let Some(ref mk) = lean_mask {
            println!(
                "  Lean Edge-2:    {}/{} sites Lean-certified (fail-closed mask, certify_ok={lean_cert_ok})",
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
    if ok { 0 } else { 1 }
}
