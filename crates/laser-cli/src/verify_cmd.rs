//! `laser verify`, `laser query`, `laser spec-lock`, and `laser audit` subcommands
//! (`LLP 0020.000 §1.1`). Split out of `main.rs` to stay cleanly under 1,050 LOC.

use std::env;
use std::fs;
use std::path::Path;
use std::process;
use std::time::Instant;

use laser_ir::{elaborate_source, load_program_from_disk_with_std};
use laser_pilot::falsify_scalar_fn;
use laser_verify::{
    apply_lean_mask_fail_closed, audit_spec_vacuity, build_module_lsrw,
    build_module_lsrw_with_diags, compute_spec_lock, find_lean_check_bin, reconcile_lean_residuals,
    run_lean_check, verify_module,
};

use crate::{
    file_has_imports, first_positional, format_span_loc, jstr,
    load_module, std_dir_arg,
};

pub(crate) fn cmd_verify(args: &[String], json: bool) -> i32 {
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

    // Optional Phase-4/6 Lean 4 Edge-2 cutpoint witness verification (`laser verify --lean`, `LLP 0020.000 §1.2`).
    let lean_summary = if use_lean {
        let Some(lean_bin) = find_lean_check_bin() else {
            eprintln!("error: `laser-lean-check` binary not found (build via `cd lean/LaserCheck && lake build`)");
            return 2;
        };
        let (lsrw, total_sites, diag_table) =
            build_module_lsrw_with_diags(&m, "cli_ir", "cli_spec");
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
        let lean_residuals = reconcile_lean_residuals(&m, &diag_table, &mask);
        Some((mask, lean_residuals, lt0.elapsed().as_secs_f64() * 1000.0))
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
        let lean_json = if let Some((ref lmask, ref lres, lms)) = lean_summary {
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
                ",\"lean_ms\":{:.3},\"lean_approved_sites\":{},\"lean_total_sites\":{},\"lean_residuals\":[{}]",
                lms,
                lmask.approved_sites,
                lmask.total_sites,
                lr_items.join(","),
            )
        } else {
            String::new()
        };
        println!(
            "{{\"ok\":{},\"elapsed_ms\":{:.3},\"verified_fns\":{},\"total_fns\":{},\"errors\":{},\"warnings\":{},\"progress_score\":{:.4},\"repair_queue\":[{}],\"counterexamples\":{}{}}}",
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
        if let Some((ref lmask, ref lres, lms)) = lean_summary {
            println!(
                "  LEAN VERIFIED ({:.2} ms, {}/{} sites Lean-certified, fail-closed mask applied)",
                lms, lmask.approved_sites, lmask.total_sites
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


pub(crate) fn cmd_query(args: &[String], json: bool) -> i32 {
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

pub(crate) fn cmd_spec_lock(args: &[String], json: bool) -> i32 {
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

pub(crate) fn cmd_audit(args: &[String], json: bool) -> i32 {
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

