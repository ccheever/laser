//! Draft [inferred]: opt-in, cheap-first proof experiment with fresh evidence.
//! @ref LLP 0002.000#p4-obligations-are-generated-modular-over-a-shallow-pure-embedding-and-composed-honestly — incomplete obligations never compose to proved
use crate::{
    lean, lean_emit,
    output::{Output, record},
};
use laser_core::Json;
use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};
#[path = "prove_goals.rs"]
mod goals;
use goals::Goal;

struct Attempt {
    ok: bool,
    timed_out: bool,
    ms: usize,
    log: String,
}
fn run(root: &Path, file: &Path, args: &[&str], log: &Path) -> Result<Attempt, String> {
    let output = fs::File::create(log).map_err(|e| e.to_string())?;
    let start = Instant::now();
    let mut child = Command::new(lean::lake())
        .args(["env", "lean"])
        .args(args)
        .arg(file)
        .current_dir(lean::project())
        .env("LEAN_PATH", root)
        .stdout(Stdio::from(output.try_clone().map_err(|e| e.to_string())?))
        .stderr(Stdio::from(output))
        .spawn()
        .map_err(|e| format!("launch Lean: {e}"))?;
    let (ok, timed_out) = loop {
        if let Some(status) = child.try_wait().map_err(|e| e.to_string())? {
            break (status.success(), false);
        }
        let budget = if file.file_name().is_some_and(|n| n == "ShallowProgram.lean") {
            180
        } else {
            10
        };
        if start.elapsed() > Duration::from_secs(budget) {
            child.kill().map_err(|e| e.to_string())?;
            child.wait().map_err(|e| e.to_string())?;
            break (false, true);
        }
        std::thread::sleep(Duration::from_millis(10));
    };
    Ok(Attempt {
        ok,
        timed_out,
        ms: start.elapsed().as_millis() as usize,
        log: fs::read_to_string(log).map_err(|e| e.to_string())?,
    })
}
fn write(path: &Path, text: &str) -> Result<(), String> {
    fs::write(path, text).map_err(|e| format!("{}: {e}", path.display()))
}
fn fresh() -> Result<PathBuf, String> {
    let parent = lean::project().join(".generated");
    fs::create_dir_all(&parent).map_err(|e| e.to_string())?;
    let n = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|e| e.to_string())?
        .as_nanos();
    let root = parent.join(format!("prove-{}-{n}", std::process::id()));
    fs::create_dir(&root).map_err(|e| e.to_string())?;
    Ok(root)
}
fn input_key(revision: &str, goals: &[Goal]) -> Result<String, String> {
    let mut hash = laser_core::sha256::Sha256::new();
    hash.update(revision.as_bytes());
    let mut paths = fs::read_dir(lean::project().join("Laser"))
        .map_err(|e| e.to_string())?
        .map(|p| p.map(|p| p.path()))
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;
    paths.extend([
        lean::project().join("lean-toolchain"),
        lean::project().join("Laser.lean"),
        lean::project().join("lakefile.toml"),
    ]);
    paths.sort();
    for path in paths {
        if path.is_file() {
            hash.update(&fs::read(&path).map_err(|e| e.to_string())?);
        }
    }
    hash.update(
        &fs::read(std::env::current_exe().map_err(|e| e.to_string())?)
            .map_err(|e| e.to_string())?,
    );
    for g in goals {
        if let Some(p) = &g.prelude {
            hash.update(p.as_bytes());
        }
    }
    Ok(hash.finish_hex())
}
fn template(g: &Goal, import: &str, source: &str) -> String {
    let statement = g.statement.as_deref().unwrap_or("claim");
    let binder = if g.statement.is_none() {
        " (claim : Prop)"
    } else {
        ""
    };
    let prelude = g
        .prelude
        .clone()
        .unwrap_or_else(|| format!("import {import}\nopen Laser\n"));
    format!(
        "{prelude}\n-- Draft [inferred]; source text is data, not a theorem of correspondence.\n-- Source: {}\n-- {}\nset_option maxHeartbeats 20000\nset_option maxRecDepth 10000\n\n{}\ntheorem obligation{binder} : {statement} := by\n  sorry\n\n#print axioms obligation\n",
        source.replace('\n', " "),
        g.reason,
        if g.statement.is_some() {
            "-- Replace only the sorry; the runner rechecks the statement."
        } else {
            "-- E_UNSUPPORTED/open specification: claim is deliberately an unfilled parameter.\n-- Supply the source-linked statement before attempting a proof."
        }
    )
}
fn proof_module(g: &Goal, import: &str, tactic: &str) -> String {
    let prelude = g.prelude.clone().unwrap_or_else(|| {
        format!(
            "import {import}\nopen Laser\ndef goal : Prop := {}\n",
            g.statement.as_deref().unwrap()
        )
    });
    // Lean 4.34 generates fresh native-check axioms under the theorem name.
    // Refuse an input declaration masquerading as one before running tactics.
    format!(
        "import Lean.Elab.Term\n{prelude}\nset_option maxHeartbeats 20000\nset_option maxRecDepth 10000\nrun_elab do\n  let forged := (← Lean.getEnv).constants.fold (init := false) fun found name _ =>\n    found || name.toString.startsWith \"obligation._native.\"\n  if forged then throwError \"input declares reserved native proof name\"\ntheorem obligation : goal := by\n  {tactic}\n#print axioms obligation\n"
    )
}
fn axioms(log: &str) -> Option<Vec<String>> {
    if log.contains("sorryAx") {
        return None;
    }
    let deps = log.rfind("'obligation' depends on axioms:");
    let none = log.rfind("'obligation' does not depend on any axioms");
    if none.is_some_and(|at| deps.is_none_or(|deps| at > deps)) {
        return Some(vec![]);
    }
    let at = deps?;
    let text = &log[at..];
    let start = text.find('[')?;
    let end = text[start..].find(']')? + start;
    Some(
        text[start + 1..end]
            .split(',')
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string)
            .collect(),
    )
}
fn native_certificate_axiom(name: &str) -> bool {
    name.strip_prefix("obligation._native.bv_decide.ax_")
        .is_some_and(|suffix| {
            !suffix.is_empty() && suffix.chars().all(|c| c.is_ascii_digit() || c == '_')
        })
}
fn accepted_axioms(xs: &[String], certificate_replayed: bool) -> bool {
    xs.iter().all(|a| {
        matches!(
            a.as_str(),
            "propext"
                | "Quot.sound"
                | "Classical.choice"
                | "Lean.ofReduceBool"
                | "Lean.trustCompiler"
        ) || certificate_replayed && native_certificate_axiom(a)
    })
}
fn json_strings(xs: &[String]) -> Json {
    Json::Array(xs.iter().cloned().map(Json::from).collect())
}
fn compose(statuses: &[String], assumptions: &[String]) -> &'static str {
    if statuses.iter().any(|s| s == "counterexample") {
        "counterexample"
    } else if statuses.iter().any(|s| s == "unsupported") {
        "unsupported"
    } else if statuses.iter().any(|s| s == "unknown") {
        "unknown"
    } else if !assumptions.is_empty() || statuses.iter().any(|s| s == "proved-under") {
        "proved-under"
    } else {
        "proved"
    }
}

pub(crate) fn execute(path: &str, out: &mut Output<'_>) -> Result<i32, String> {
    let c = lean::load(path)?;
    if c.errors() != 0 {
        c.diagnostics(out);
        return Ok(2);
    }
    let mut goals = goals::collect(&c);
    goals.extend(goals::sidecars(&c, Path::new(path))?);
    let input_key = input_key(&c.inputs.revision, &goals)?;
    let root = fresh()?;
    let mut embedding_error = None;
    let shallow =
        match lean_emit::emit_shallow(&c.files, c.tables.as_ref().unwrap(), &c.inputs.revision) {
            Ok(text) => Some(text),
            Err(r) => {
                out.diagnostic(
                    &laser_core::Diagnostic::error(
                        "E_UNSUPPORTED",
                        r.span,
                        format!("Lean proof profile: {}", r.message),
                    ),
                    &c.inputs.sources,
                    &c.inputs.revision,
                );
                embedding_error = Some(format!("E_UNSUPPORTED: {}", r.message));
                None
            }
        };
    let build_start = Instant::now();
    lean::process(
        Command::new(lean::lake())
            .arg("build")
            .current_dir(lean::project()),
        "building proof prelude",
    )?;
    let build_ms = build_start.elapsed().as_millis() as usize;
    let mut validation_ms = 0;
    let mut validated = false;
    if let Some(shallow) = shallow {
        let file = root.join("ShallowProgram.lean");
        // No old .olean or report can be consumed: root was exclusively created.
        write(&file, &shallow)?;
        let olean = root.join("ShallowProgram.olean");
        let a = run(
            &root,
            &file,
            &["-o", olean.to_str().unwrap()],
            &root.join("validation.log"),
        )?;
        validation_ms = a.ms;
        validated = a.ok && olean.is_file() && !a.log.contains("sorryAx");
        if !validated {
            embedding_error = Some(format!(
                "shallow corpus validation failed or exceeded budget; see {}",
                root.join("validation.log").display()
            ));
        }
    }
    let import = if validated { "ShallowProgram" } else { "Laser" };
    let pilot = if validated {
        crate::test_support::reports(&c, None, None)
    } else {
        vec![]
    };
    let mut results = Vec::new();
    let mut all_statuses = Vec::new();
    let mut all_assumptions = Vec::new();
    let mut item_results: std::collections::BTreeMap<String, (Vec<String>, Vec<String>)> =
        std::collections::BTreeMap::new();
    for (i, g) in goals.iter().enumerate() {
        let start = Instant::now();
        let name = format!("Obligation{i:03}");
        let file = root.join(format!("{name}.lean"));
        let source = c.inputs.sources.get(g.span.file).slice(g.span);
        write(&file, &template(g, import, source))?;
        let mut r = record("proof-obligation", &c.inputs.revision);
        r.set("id", name.as_str());
        r.set("item", g.item.as_str());
        r.set("obligation", g.kind.as_str());
        r.set(
            "span",
            laser_core::diag::span_json(&c.inputs.sources, g.span),
        );
        r.set("source", source);
        r.set("module", file.to_string_lossy().as_ref());
        r.set("input_key", input_key.as_str());
        if let Some(path) = &g.specification {
            r.set("specification_file", path.as_str());
        }
        r.set(
            "statement",
            g.statement.as_deref().map(Json::from).unwrap_or(Json::Null),
        );
        let mut status = if !validated || g.reason.starts_with("E_UNSUPPORTED") {
            "unsupported"
        } else {
            "unknown"
        };
        let mut step = "none".to_string();
        let mut attempts = Vec::new();
        let mut deps = Vec::new();
        let mut assumptions = g.assumptions.clone();
        let mut reason = embedding_error.as_deref().unwrap_or(&g.reason).to_string();
        let failure = pilot.iter().find(|p| {
            g.kind == "test-case"
                && p.name == g.item
                && matches!(p.status.as_str(), "failed" | "trap")
        });
        if let Some(failure) = failure {
            let original = lean::portable(&c, failure)?;
            let replayed = crate::test_support::reports(&c, Some(&g.item), None)
                .iter()
                .find(|p| p.name == g.item)
                .map(|p| lean::portable(&c, p))
                .transpose()?;
            if replayed.as_ref() == Some(&original) {
                status = "counterexample";
                step = "Pilot-replay".into();
                r.set("counterexample", original);
                r.set("replay", format!("laser test {path} {}", g.item));
                reason = "The original source test fails reproducibly under Pilot; no model-only counterexample is promoted.".into();
            }
        }
        if validated && g.statement.is_some() && status != "counterexample" {
            let tactics = [
                (
                    "grind",
                    "grind [goal, Shallow.binary_add, Shallow.binary_sub, Shallow.binary_mul, Shallow.checked_safe_iff, Shallow.inBounds, IntKind.bounds]",
                ),
                (
                    "omega",
                    "simp only [goal]; intros; simp only [Shallow.binary_add, Shallow.binary_sub, Shallow.binary_mul, Shallow.checked_safe_iff, Shallow.inBounds, IntKind.bounds]; omega",
                ),
                ("bv_decide", "unfold goal; intros; bv_decide?"),
                (
                    "simp-prelude",
                    "simp [goal, Shallow.binary_add, Shallow.binary_sub, Shallow.binary_mul, Shallow.checked_safe_iff, Shallow.inBounds, IntKind.bounds]",
                ),
            ];
            for (label, tactic) in tactics {
                let candidate = root.join(format!("{name}-{label}.lean"));
                write(&candidate, &proof_module(g, import, tactic))?;
                let a = run(
                    &root,
                    &candidate,
                    &[],
                    &root.join(format!("{name}-{label}.log")),
                )?;
                let mut attempt = Json::object();
                attempt.set("step", label);
                attempt.set("wall_ms", a.ms);
                attempt.set("timeout", a.timed_out);
                attempt.set("success", a.ok);
                attempts.push(attempt);
                if !a.ok {
                    continue;
                }
                // bv_decide? persists an LRAT certificate when SAT was needed.
                // Replay its suggested bv_check; success without SAT needs no file.
                let mut final_tactic = tactic.to_string();
                let mut proof_log = a.log.clone();
                let mut certificate_replayed = false;
                if label == "bv_decide" {
                    if let Some(line) = a
                        .log
                        .lines()
                        .find_map(|line| line.find("bv_check ").map(|at| &line[at..]))
                    {
                        final_tactic = format!("unfold goal; intros; {}", line.trim());
                        write(&candidate, &proof_module(g, import, &final_tactic))?;
                        let replay = run(
                            &root,
                            &candidate,
                            &[],
                            &root.join(format!("{name}-certificate.log")),
                        )?;
                        if !replay.ok {
                            continue;
                        }
                        proof_log = replay.log;
                        certificate_replayed = true;
                        r.set("certificate_replayed", true);
                    } else if let Some(line) = a
                        .log
                        .lines()
                        .find_map(|line| line.find("bv_normalize").map(|at| &line[at..]))
                    {
                        final_tactic = format!("unfold goal; intros; {}", line.trim());
                        r.set(
                            "certificate",
                            "normalization only; no SAT certificate needed",
                        );
                    } else {
                        // Never accept a SAT proof whose replay command was lost.
                        continue;
                    }
                }
                let Some(xs) = axioms(&proof_log) else {
                    continue;
                };
                deps = xs;
                if !accepted_axioms(&deps, certificate_replayed) {
                    continue;
                }
                for axiom in deps.iter().filter(|name| native_certificate_axiom(name)) {
                    assumptions.push(format!("Lean code generator/native LRAT checker: {axiom}"));
                }
                assumptions.push("trusted Rust parser/resolver/checker".into());
                assumptions.push(format!(
                    "operand-bounds({}:{}); unproved source-range premises, including host lengths",
                    g.span.file.0, g.span.start
                ));
                assumptions.push("shallow-adequacy(nonliteral constructs); per-item native_decide corpus validation only".into());
                status = "proved-under";
                step = label.into();
                // Keep a sorry-free corpus artifact; the editable template survives.
                write(
                    &root.join(format!("{name}-proved.lean")),
                    &proof_module(g, import, &final_tactic),
                )?;
                reason = "Lean checked the sufficient condition; source correspondence assumptions remain open.".into();
                break;
            }
        }
        let elapsed = start.elapsed().as_millis() as usize;
        r.set("status", status);
        r.set("step", step.as_str());
        r.set("wall_ms", elapsed);
        r.set("tokens", 0usize);
        r.set("agent_hook", "agent-with-proof-corpus (not implemented)");
        r.set("assumptions", json_strings(&assumptions));
        r.set("axioms", json_strings(&deps));
        r.set("attempts", Json::Array(attempts));
        r.set("reason", reason.as_str());
        r.set("partial_correctness", true);
        let item = item_results.entry(g.item.clone()).or_default();
        item.0.push(status.into());
        item.1.extend(assumptions.clone());
        all_statuses.push(status.to_string());
        all_assumptions.extend(assumptions);
        out.emit(r.clone());
        results.push(r);
    }
    let mut items = Vec::new();
    for (name, (statuses, mut assumptions)) in item_results {
        assumptions.sort();
        assumptions.dedup();
        let mut r = Json::object();
        r.set("item", name);
        r.set("status", compose(&statuses, &assumptions));
        r.set("obligations", statuses.len());
        r.set("assumptions", json_strings(&assumptions));
        items.push(r);
    }
    all_assumptions.sort();
    all_assumptions.dedup();
    let mut summary = record("proof-profile", &c.inputs.revision);
    summary.set(
        "status",
        if validated {
            compose(&all_statuses, &all_assumptions)
        } else {
            "unsupported"
        },
    );
    summary.set("obligations", goals.len());
    summary.set("input_key", input_key.as_str());
    for status in [
        "proved",
        "proved-under",
        "counterexample",
        "unknown",
        "unsupported",
    ] {
        summary.set(
            status,
            all_statuses.iter().filter(|s| s.as_str() == status).count(),
        );
    }
    summary.set("items", Json::Array(items));
    summary.set("assumptions", json_strings(&all_assumptions));
    summary.set("shallow_validated", validated);
    summary.set("prelude_build_ms", build_ms);
    summary.set("validation_ms", validation_ms);
    let mut proved_times = results
        .iter()
        .filter(|r| {
            matches!(
                r.get("status").and_then(Json::as_str),
                Some("proved" | "proved-under")
            )
        })
        .filter_map(|r| r.get("wall_ms").and_then(Json::as_i64))
        .collect::<Vec<_>>();
    proved_times.sort();
    summary.set(
        "median_proved_wall_ms",
        proved_times
            .get(proved_times.len() / 2)
            .map(|n| Json::from(*n))
            .unwrap_or(Json::Null),
    );
    summary.set(
        "median_proved_tokens",
        if proved_times.is_empty() {
            Json::Null
        } else {
            Json::from(0usize)
        },
    );
    summary.set(
        "evidence",
        root.join("evidence.jsonl").to_string_lossy().as_ref(),
    );
    summary.set("trusted_base","Lean kernel; Lean code generator for native_decide/bv_check; Rust front end and extraction; value/store/prelude primitives. No compiler/runtime refinement claimed.");
    summary.set("agent_hook", "agent-with-proof-corpus (not implemented)");
    let mut evidence = results
        .iter()
        .map(Json::to_string_compact)
        .collect::<Vec<_>>();
    evidence.push(summary.to_string_compact());
    write(&root.join("evidence.jsonl"), &(evidence.join("\n") + "\n"))?;
    out.emit(summary);
    Ok(
        if !validated || all_statuses.iter().any(|s| s == "unsupported") {
            2
        } else if compose(&all_statuses, &all_assumptions) == "proved" {
            0
        } else {
            1
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn open_or_refuted_dependencies_never_compose_to_proved() {
        assert_eq!(
            compose(&["proved".into(), "unknown".into()], &[]),
            "unknown"
        );
        assert_eq!(
            compose(&["proved".into()], &["asserted helper".into()]),
            "proved-under"
        );
        assert_eq!(
            compose(&["proved-under".into(), "counterexample".into()], &[]),
            "counterexample"
        );
        assert_eq!(
            compose(&["proved".into(), "unsupported".into()], &[]),
            "unsupported"
        );
        assert_eq!(compose(&["proved".into()], &[]), "proved");
    }
    #[test]
    fn sorry_and_unknown_axioms_are_not_evidence() {
        assert!(axioms("'obligation' depends on axioms: [sorryAx]").is_none());
        assert!(!accepted_axioms(&["my_false_helper".into()], false));
        assert!(accepted_axioms(
            &["propext".into(), "Lean.ofReduceBool".into()],
            false
        ));
        let native = vec!["obligation._native.bv_decide.ax_1_5".into()];
        assert!(!accepted_axioms(&native, false));
        assert!(accepted_axioms(&native, true));
        assert_eq!(
            axioms(
                "'obligation' does not depend on any axioms\n'obligation' depends on axioms: [false_helper]"
            ),
            Some(vec!["false_helper".into()])
        );
    }
}
