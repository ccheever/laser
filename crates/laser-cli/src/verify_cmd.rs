//! `laser verify`, `laser query`, `laser spec-lock`, and `laser audit` subcommands
//! (`LLP 0020.000 §1.1`). Split out of `main.rs` to stay cleanly under 1,050 LOC.

use std::env;
use std::fs;
use std::path::Path;
use std::process;
use std::time::Instant;

use crate::target::{self, Target};
use laser_ir::{elaborate_for_width, load_program_from_disk_with_std, IrModule};
use laser_pilot::falsify_scalar_fn;
use laser_verify::{
    ClauseVerdict, apply_lean_mask_fail_closed, audit_spec_vacuity, LeanCheckMask, LeanResidualDiag, VerifyReport,
    build_module_lsrw_with_diags, compute_spec_lock, contracts::{strict_failures, CertificationFailure},
    find_lean_check_bin, reconcile_lean_residuals, run_lean_check, verify_module,
};

use crate::{
    file_has_imports, first_positional, jstr, std_dir_arg,
};

use laser_syntax::compact::SourceMap;

mod checks;
mod entry;
mod parents;

pub(crate) struct Graph {
    pub entry: IrModule,
    pub deps: Vec<IrModule>,
    pub errors: Vec<String>,
    pub map: Option<SourceMap>,
    pub dep_maps: std::collections::BTreeMap<String, SourceMap>,
}

impl Graph {
    fn source_name(&self, name: &str) -> String {
        if self.map.is_some() {
            crate::effects::display(name)
        } else {
            name.to_owned()
        }
    }

    pub(super) fn function_index(&self, name: &str) -> Option<usize> {
        let mut hits = self.entry.functions.iter().enumerate().filter(|(_, f)| {
            f.name == name || (self.map.is_some() && crate::effects::display(&f.name) == name)
        });
        let (idx, _) = hits.next()?;
        hits.next().is_none().then_some(idx)
    }

    pub(super) fn revision(&self) -> String {
        let source = self.map.as_ref().map_or(&self.entry.source, |map| &map.source);
        let mut revision = laser_sunfish::blake3_hex(source.as_bytes());
        if !self.deps.is_empty() {
            for dep in &self.deps {
                revision.push_str(&laser_sunfish::blake3_hex(dep.name.as_bytes()));
                let source = self.dep_maps.get(&dep.name).map_or(&dep.source, |map| &map.source);
                revision.push_str(&laser_sunfish::blake3_hex(source.as_bytes()));
            }
            revision = laser_sunfish::blake3_hex(revision.as_bytes());
        }
        revision
    }
}

pub(crate) fn load_graph(
    path: &str,
    std_dir: Option<&Path>,
) -> Result<Graph, String> {
    load_target_graph(path, std_dir, Target::Portable)
}

fn load_target_graph(path: &str, std_dir: Option<&Path>, target: Target) -> Result<Graph, String> {
    let p = Path::new(path);
    if file_has_imports(p) {
        let mut prog = load_program_from_disk_with_std(p, std_dir)?;
        let entry_stem = p.file_stem().and_then(|s| s.to_str()).unwrap_or("module");
        let mut dep_errors = Vec::new();
        for d in &prog.diagnostics {
            if d.severity == laser_ir::Severity::Error {
                dep_errors.push(format!("[{}] {}", d.code, d.message));
            }
        }
        for dm in &prog.modules {
            if dm.name != entry_stem {
                for d in &dm.diagnostics {
                    if d.severity == laser_ir::Severity::Error {
                        dep_errors.push(crate::project::diagnostic(&prog, &dm.name, d));
                    }
                }
            }
        }
        let idx = prog.modules.iter().position(|m| m.name == entry_stem)
            .ok_or_else(|| format!("entry module `{entry_stem}` not found"))?;
        Ok(Graph {
            entry: prog.modules.remove(idx),
            deps: prog.modules,
            errors: dep_errors,
            map: prog.k_sources.remove(entry_stem),
            dep_maps: prog.k_sources,
        })
    } else {
        let (name, src, map) = crate::mapped_input(path)?;
        Ok(Graph { entry: elaborate_for_width(&name, &src, target.width()), deps: vec![], errors: vec![], map, dep_maps: Default::default() })
    }
}

fn failed_claims(m: &IrModule, rep: &VerifyReport, lean: Option<&LeanVerdict>) -> Vec<String> {
    if let Some(verdict) = lean {
        return verdict.errors.iter().map(|e| format!("{}.{}", m.name, e.message())).collect();
    }
    let mut errors = Vec::new();
    for (f, report) in m.functions.iter().zip(&rep.functions) {
        for (name, failed) in [
            ("no_alloc", f.certify.no_alloc && !report.certified_no_alloc),
            ("no_trap", f.certify.no_trap && !report.certified_no_trap),
            (
                "bounds_eliminated",
                f.certify.bounds_eliminated && !report.certified_bounds_eliminated,
            ),
        ] {
            if failed {
                errors.push(format!("{}.{} failed certify {name}", m.name, f.name));
            }
        }
    }
    errors
}

// @ref LLP 0018.000#11-step-40--closing-both-verifier-bug-classes--compiler-seams-structurally —
// "certify" and "ensures" are independent. Collect the latter across the
// loaded graph before deciding whether to report a proof.
#[derive(Default)]
struct Postconditions(Vec<(String, String, usize, ClauseVerdict)>);

impl Postconditions {
    fn ok(&self) -> bool {
        self.0.iter().all(|c| c.3 == ClauseVerdict::Proved)
    }

    fn proved_for(&self, module: &str, name: &str) -> bool {
        let mut matches = self.0.iter().filter(|c| c.0 == module && c.1 == name).peekable();
        matches.peek().is_some() && matches.all(|c| c.3 == ClauseVerdict::Proved)
    }

    fn json(&self) -> String {
        let clauses = self
            .0
            .iter()
            .map(|(module, name, i, status)| {
                format!(
                    r#"{{"module":{},"fn":{},"clause":{i},"status":"{status:?}"}}"#,
                    jstr(module),
                    jstr(name)
                )
            })
            .collect::<Vec<_>>()
            .join(",");
        format!(
            r#","postconditions_ok":{},"postconditions":[{clauses}]"#,
            self.ok()
        )
    }

    fn print(&self) {
        for (module, name, i, status) in &self.0 {
            println!("  {module}.{name} ensures #{i}: {status:?}");
        }
    }
}

struct LeanVerdict {
    mask: LeanCheckMask,
    residuals: Vec<LeanResidualDiag>,
    errors: Vec<CertificationFailure>,
    elapsed_ms: f64,
}

fn check_lean(m: &mut IrModule, dump: bool, posts: &mut Postconditions) -> Result<LeanVerdict, i32> {
    let Some(bin) = find_lean_check_bin() else {
        eprintln!("error: `laser-lean-check` binary not found (build via `cd lean/LaserCheck && lake build`)");
        return Err(2);
    };
    let (ir, spec) = target::witness_keys(m, ("cli_ir", "cli_spec"));
    let (lsrw, sites, table) = build_module_lsrw_with_diags(m, &ir, &spec);
    let tmp = env::temp_dir().join(format!("laser_cli_{}.lsrw", process::id()));
    fs::write(&tmp, &lsrw).map_err(|e| {
        eprintln!("failed to write temp .lsrw: {e}");
        2
    })?;
    let started = Instant::now();
    let result = if m.pointer_width.is_some() {
        laser_verify::lean_mask::replay_sized(m, &bin, &tmp, &ir, &spec)
    } else {
        run_lean_check(&bin, &tmp, sites, None).and_then(|mask| {
            apply_lean_mask_fail_closed(m, &mask)?;
            Ok(mask)
        })
    };
    let _ = fs::remove_file(&tmp);
    if dump {
        if let Ok(dest) = env::var("LASER_DUMP_LSRW") {
            let _ = fs::write(dest, &lsrw);
        }
    }
    let mask = result.map_err(|e| {
        eprintln!("{}: {e}", m.name);
        1
    })?;

    for f in &m.functions {
        for i in 0..f.ensures.len() {
            let status = table.clause_verdict(&mask, f.id.0, i);
            posts.0.push((m.name.clone(), f.name.clone(), i + 1, status));
        }
    }
    let errors = strict_failures(m, &mask);
    Ok(LeanVerdict {
        residuals: reconcile_lean_residuals(m, &table, &mask),
        mask,
        errors,
        elapsed_ms: started.elapsed().as_secs_f64() * 1000.0,
    })
}

fn check_contracts(
    m: &mut IrModule,
    report: &VerifyReport,
    lean: bool,
    dump: bool,
    posts: &mut Postconditions,
) -> Result<Option<LeanVerdict>, i32> {
    if m.pointer_width.is_some() && m.has_errors() {
        return Ok(None);
    }
    if lean {
        return check_lean(m, dump, posts).map(Some);
    }
    for (fi, f) in m.functions.iter().enumerate() {
        for i in 0..f.ensures.len() {
            let status = report
                .functions
                .get(fi)
                .filter(|r| r.fn_name == f.name)
                .and_then(|r| r.ensures_verdicts.get(i))
                .copied()
                .unwrap_or(ClauseVerdict::Unsupported);
            posts
                .0
                .push((m.name.clone(), f.name.clone(), i + 1, status));
        }
    }
    Ok(None)
}

// @ref LLP 0018.000#summary — imported declarations are usable as bounds only
// when the definitions in the entire loaded graph meet their obligations.
fn checked_entry(
    target: Target,
    path: &str,
    std_dir: Option<&Path>,
    use_lean: bool,
) -> Result<(Graph, Postconditions), i32> {
    let mut posts = Postconditions::default();
    let mut graph = load_target_graph(path, std_dir, target).map_err(|e| {
        eprintln!("{e}");
        2
    })?;
    for dep in &mut graph.deps {
        if dep.has_errors() {
            continue; // load_graph already recorded these diagnostics.
        }
        if let Some(map) = graph.dep_maps.get(&dep.name) {
            for d in audit_spec_vacuity(dep) {
                let line = map.origin(d.span).map_or(0, |o| o.line);
                graph.errors.push(format!("{}.lsrk: K line {line}: [{}] {}", dep.name, d.code, d.message));
            }
        }
        let rep = verify_module(dep);
        let summary = check_contracts(dep, &rep, use_lean, false, &mut posts)?;
        graph.errors.extend(failed_claims(dep, &rep, summary.as_ref()));
    }
    Ok((graph, posts))
}

pub(crate) fn cmd_verify(args: &[String], json: bool, target: Target) -> i32 {
    let Some(path) = first_positional(args) else {
        eprintln!("usage: laser verify <file.lsr> [--std-dir <dir>] [--lean|--tier1-only] [--explain] [--json]");
        return 2;
    };
    let std_dir = std_dir_arg(args);
    let explain = args.iter().any(|a| a == "--explain");
    let use_lean = !args.iter().any(|a| a == "--tier1-only");
    if !use_lean && args.iter().any(|a| a=="--lean") {
        eprintln!("--lean and --tier1-only are mutually exclusive");
        return 2;
    }
    let vmode = if use_lean { "lean4" } else { "tier1-only" };
    let t0 = Instant::now();
    let (Graph { entry: mut m, errors: dep_errors, map, deps, dep_maps }, mut posts) = match checked_entry(target, path, std_dir.as_deref(), use_lean) {
        Ok(v) => v,
        Err(code) => return code,
    };
    let mut rep = verify_module(&mut m);
    let vac = audit_spec_vacuity(&m);

    let mut lean_summary = match check_contracts(&mut m, &rep, use_lean, true, &mut posts) {
        Ok(summary) => summary,
        Err(code) => return code,
    };
    if let Some(source_map) = map.as_ref().filter(|_| !m.has_errors()) {
        checks::range_hints(&m, &mut rep.repair_queue, lean_summary.as_mut());
        if let Some(verdict) = lean_summary.as_mut() {
            checks::loop_hints(&m, source_map, verdict);
        }
    }
    let post_json = posts.json();
    let claims = failed_claims(&m, &rep, lean_summary.as_ref());
    let feedback = map.as_ref().zip(lean_summary.as_ref()).map(|(map, v)| {
        crate::feedback::explain(&m, Some(map), &v.errors)
    });
    let details = feedback.as_ref().map_or("", |f| f.json.as_str());
    let loc = |span| crate::effects::location(&m, map.as_ref(), span);
    let traces = rep.functions.iter().enumerate().filter_map(|(i, f)| {
        if !m.functions[i].certify.no_alloc || (f.certified_no_alloc && dep_errors.is_empty()) {
            return None;
        }
        let trace = crate::effects::explain(&m, &deps, map.as_ref(), &dep_maps, i);
        trace.blocks_no_alloc().then_some(trace)
    }).collect::<Vec<_>>();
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

    // Lean checks the requested obligations. A residual outside the
    // requested class (e.g. arithmetic with bounds_eliminated) is permitted.
    let lean_ok = !(m.pointer_width.is_some() && m.has_errors()) && dep_errors.is_empty() && lean_summary.as_ref().is_none_or(|v| v.errors.is_empty());
    // Beam's legacy exit code tracks the requested certify properties.
    // K also requires every source postcondition to pass.
    let size = target::label(&m, json);
    let portable = path.ends_with(".lsrk");
    let ok = (!portable || posts.ok()) && !m.has_errors() && vac.is_empty() && lean_ok
        && (use_lean || (rep.certify_ok && rep.repair_queue.is_empty()));
    // Report outstanding work once. A Tier-1 failure on a caller can be
    // discharged by an independently checked helper contract. Keep loop
    // invariants and termination diagnostics even if every site passed.
    let mut sites_done = std::collections::BTreeSet::new();
    if let Some(verdict) = &lean_summary {
        for fm in &verdict.mask.fn_masks {
            if fm.cutpoints_ok && !fm.approved_sites.is_empty() {
                if let Some(f) = m.functions.get(fm.fn_id as usize).filter(|f| f.id.0 == fm.fn_id) {
                    sites_done.insert(&f.name);
                }
            }
        }
        for residual in &verdict.residuals {
            sites_done.remove(&residual.fn_name);
        }
    }
    let repairs: Vec<_> = rep.repair_queue.iter().filter(|r| {
        if use_lean && r.kind.starts_with("postcondition") {
            return !posts.proved_for(&m.name, &r.fn_name);
        }
        !sites_done.contains(&r.fn_name) || !matches!(r.kind, "arith_overflow" | "bounds_check" | "callee_requires")
    }).collect();
    let unresolved = posts.0.iter().filter(|c| c.3 != ClauseVerdict::Proved).count();
    let errors = m.diagnostics.iter().filter(|d| d.severity == laser_ir::Severity::Error).count()
        + repairs.iter().filter(|r| !r.kind.starts_with("postcondition")).count()
        + unresolved + dep_errors.len() + claims.len();
    if json {
        let scope = if portable && m.pointer_width.is_some() { r#""scope":"target-k","assembly_verified":false,"# } else if portable { r#""scope":"portable-k","assembly_verified":false,"# } else { "" };
        let diagnostics = if portable {
            entry::json(path, &m, map.as_ref())
        } else {
            String::new()
        };
        let lean_json = if let Some(LeanVerdict { mask: lmask, residuals: lres, elapsed_ms: lms, .. }) = &lean_summary {
            let lr_items: Vec<String> = lres
                .iter()
                .map(|r| {
                    let (loc, span) = loc(r.span);
                    let site_json = match r.site_id {
                        Some(sid) => sid.to_string(),
                        None => "null".to_string(),
                    };
                    format!(
                        "{{\"fn\":{},\"loc\":{},\"span\":[{},{}],\"site_id\":{},\"site_kind\":{},\"reason_code\":{},\"detail\":{},\"hint\":{}}}",
                        jstr(&r.fn_name),
                        jstr(&loc),
                        span.start,
                        span.end,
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
                lean_ok,
                lr_items.join(","),
            )
        } else {
            String::new()
        };
        println!(
            "{{{scope}\"ok\":{},\"certify_ok\":{},\"verification_mode\":\"{vmode}\"{post_json}{details}{size},\"certification_errors\":[{}],\"allocation_traces\":[{}],\"elapsed_ms\":{:.3},\"progress_basis\":\"tier1\",\"verified_fns\":{},\"total_fns\":{},\"errors\":{},\"warnings\":{},\"progress_score\":{:.4},\"repair_queue\":[{}],\"counterexamples\":{}{}{diagnostics}}}",
            ok,
            (use_lean || rep.certify_ok) && lean_ok,
            dep_errors.iter().chain(&claims).map(|e| jstr(e)).collect::<Vec<_>>().join(","),
            traces.iter().map(|t| t.json()).collect::<Vec<_>>().join(","),
            elapsed_ms,
            rep.verified_fns,
            rep.functions.len(),
            errors,
            rep.total_warnings,
            rep.progress_score(),
            repairs.iter()
                .map(|r| format!(
                    "{{\"fn\":{},\"priority\":{},\"kind\":{},\"span\":[{},{}],\"detail\":{},\"hint\":{}}}",
                    jstr(&r.fn_name),
                    r.priority as u32,
                    jstr(r.kind),
                    loc(r.span).1.start,
                    loc(r.span).1.end,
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
            "verify {path}: {} ({elapsed_ms:.2} ms)",
            if !ok { "RESIDUALS" }
            else if !posts.ok() { "CERTIFY CLAIMS ONLY" }
            else if !use_lean { "TIER-1 ONLY" }
            else if posts.0.is_empty() && m.functions.iter().all(|f| f.certify.is_empty()) {
                "CHECKED (no entry certify claims or postconditions)"
            }
            else if portable { "PROVED (portable K claims and postconditions only)" }
            else { "PROVED (claims and postconditions only)" },
        );
        println!("  Tier-1 verified {}/{} fns, score={:.3}",
            rep.verified_fns, rep.functions.len(), rep.progress_score());
        for trace in &traces { trace.print(); }
        posts.print();
        for claim in feedback.as_ref().map_or(&claims, |f| &f.messages) {
            println!("  {claim}");
        }
        for de in &dep_errors {
            println!("  dependency error: {de}");
        }
        for f in &rep.functions {
            println!(
                "  Tier-1 fn {}: {}/{} checks deleted, {} farkas certs, {} residuals",
                f.fn_name,
                f.checks_deleted,
                f.checks_total,
                f.farkas_certs,
                f.residuals.len()
            );
        }
        if let Some(LeanVerdict { mask: lmask, residuals: lres, elapsed_ms: lms, .. }) = &lean_summary {
            println!(
                "  LEAN {} ({:.2} ms, {}/{} sites Lean-certified, fail-closed mask applied)",
                if !lean_ok { "CERTIFY_FAILED" } else if !posts.ok() { "POSTCONDITION INCOMPLETE" } else { "CHECKED" },
                lms,
                lmask.approved_sites,
                lmask.total_sites
            );
            for lr in lres {
                let (loc, _) = loc(lr.span);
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
                loc(d.span).0,
                d.message
            );
            if let Some(h) = &d.hint {
                println!("    hint: {h}");
            }
        }
        if explain {
            for (idx, r) in repairs.iter().enumerate() {
                println!(
                    "  Tier-1 repair #{idx} [P{} {}] {} ({}): {}",
                    r.priority as u32,
                    r.kind,
                    r.fn_name,
                    loc(r.span).0,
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

fn load_entry_module(path:&str, std_dir:Option<&Path>) -> Result<(IrModule, Vec<String>),String> {
    let graph = load_graph(path, std_dir)?;
    Ok((graph.entry, graph.errors))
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
        eprintln!("usage: laser query <effects|facts|layout|checks|parents> ... [--std-dir <dir>] [--json]");
        return 2;
    }
    let std_dir = std_dir_arg(args);
    let pos = query_positionals(&args[1..]);
    match args[0].as_str() {
        "parents" => parents::query(&pos, json),
        "effects" => crate::effects::query(&args[1..], json),
        "facts" => {
            let Some(&spec) = pos.first() else {
                eprintln!("usage: laser query facts <file.lsr|file.lsrk>:<line> [--std-dir <dir>] [--json]");
                return 2;
            };
            let (path, line_num) = match spec.rsplit_once(':') {
                Some((p, l)) => match l.parse::<u32>() {
                    Ok(n) if n > 0 => (p, n),
                    _ => {
                        eprintln!("expected a positive source line after the file name");
                        return 2;
                    }
                },
                None => (spec, 1),
            };
            let mut graph = match load_graph(path, std_dir.as_deref()) {
                Ok(v) => v,
                Err(e) => {
                    eprintln!("{e}");
                    return 2;
                }
            };
            if !graph.errors.is_empty() {
                for de in &graph.errors {
                    eprintln!("dependency error: {de}");
                }
                return 1;
            }
            let rep = verify_module(&mut graph.entry);
            let mut found = Vec::new();
            let lines = if let Some(map) = &graph.map {
                map.generated_lines(&graph.entry.source, line_num as usize)
            } else {
                vec![line_num]
            };
            // @ref LLP 0034.007#source-level-checks — one K line can include
            // both a condition and its guarded statement. Keep distinct states.
            for f in &rep.functions {
                let mut seen = std::collections::BTreeSet::new();
                for line in &lines {
                    if let Some(facts) = f.facts_by_line.get(line) {
                        if seen.insert(facts) {
                            found.push((graph.source_name(&f.fn_name), facts));
                        }
                    }
                }
            }
            if json {
                println!(
                    "{{\"file\":{},\"line\":{},\"revision\":{},\"functions\":[{}]}}",
                    jstr(path),
                    line_num,
                    jstr(&graph.revision()),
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
                eprintln!("usage: laser query checks <file.lsr|file.lsrk> <fn|Owner.method> [--std-dir <dir>] [--json]");
                return 2;
            }
            checks::query(pos[0], pos[1], std_dir.as_deref(), json)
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
    let use_lean = !args.iter().any(|a| a == "--tier1-only");
    if !use_lean && args.iter().any(|a| a=="--lean") {
        eprintln!("--lean and --tier1-only are mutually exclusive");
        return 2;
    }
    let vmode = if use_lean { "lean4" } else { "tier1-only" };
    let (Graph { entry: mut m, errors: dep_errors, map, .. }, mut posts) = match checked_entry(Target::Portable, path, std_dir.as_deref(), use_lean) {
        Ok(v) => v,
        Err(code) => return code,
    };
    let rep = verify_module(&mut m);
    let vac = audit_spec_vacuity(&m);
    let lean_summary = match check_contracts(&mut m, &rep, use_lean, false, &mut posts) {
        Ok(summary) => summary,
        Err(code) => return code,
    };
    let post_json = posts.json();
    let lean_cert_ok = dep_errors.is_empty() && lean_summary.as_ref().is_none_or(|v| v.errors.is_empty());
    let claims = failed_claims(&m, &rep, lean_summary.as_ref());
    let feedback = map.as_ref().zip(lean_summary.as_ref()).map(|(map, v)| {
        crate::feedback::explain(&m, Some(map), &v.errors)
    });
    let details = feedback.as_ref().map_or("", |f| f.json.as_str());
    let lean_mask = lean_summary.as_ref().map(|v| &v.mask);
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
        "Tier1-Octagon+Farkas (UNVERIFIED --tier1-only)".to_string()
    };
    let ok = (!path.ends_with(".lsrk") || posts.ok())
        && dep_errors.is_empty()
        && vac.is_empty()
        && !m.has_errors()
        && (use_lean || rep.certify_ok)
        && lean_cert_ok;
    if json {
        println!(
            "{{\"ok\":{},\"module\":{},\"functions\":{},\"raw_functions\":[{}],\"checks_deleted\":{},\"checks_total\":{},\"vacuous_specs\":{},\"certify_ok\":{},\"verification_mode\":\"{vmode}\"{post_json}{details},\"certification_errors\":[{}],\"tcb\":{{\"edge1\":\"CST+Tier0\",\"edge2\":{},\"edge3\":\"C11-emitter (3-arm matrix + 4800-exec fuzz + Sunfish provenance)\",\"edge4\":\"Clang-fno-strict-aliasing\",\"edge5\":\"both-side-raw-counted\"}}}}",
            ok,
            jstr(&m.name),
            m.functions.len(),
            raw_fns.iter().map(|s| jstr(s)).collect::<Vec<_>>().join(","),
            deleted_checks,
            total_checks,
            vac.len(),
            (use_lean || rep.certify_ok) && lean_cert_ok,
            dep_errors.iter().chain(&claims).map(|e| jstr(e)).collect::<Vec<_>>().join(","),
            jstr(&edge2_label),
        );
    } else {
        println!("Laser v2 Audit Report — `{}`", m.name);
        posts.print();
        for claim in feedback.as_ref().map_or(&claims, |f| &f.messages) {
            println!("  {claim}");
        }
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
