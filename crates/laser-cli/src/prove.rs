//! Draft [inferred]: opt-in, cheap-first proof experiment with fresh evidence.
//! @ref LLP 0002.000#p4-obligations-are-generated-modular-over-a-shallow-pure-embedding-and-composed-honestly — incomplete obligations never compose to proved
use crate::{
    lean, lean_emit,
    output::{Output, record},
};
use laser_core::Json;
use std::{
    ffi::OsStr,
    fs,
    io::Read,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    time::{Duration, Instant},
};
#[path = "prove_clauses.rs"]
mod clauses;
#[path = "prove_coverage.rs"]
mod coverage;
#[path = "prove_goals.rs"]
mod goals;
#[path = "prove_witness.rs"]
mod witness;
use goals::Goal;

const AGREEMENT_SCOPE: &str = "Promotion requires Lean-vs-Pilot agreement and obligation-specific Pilot operation/back-edge/dependency coverage; failing tests may be covered-by-replay. Tested inputs and paths do not establish general adequacy.";

struct Attempt {
    ok: bool,
    timed_out: bool,
    ms: usize,
    log: String,
}
fn run(root: &Path, file: &Path, args: &[&OsStr], log: &Path) -> Result<Attempt, String> {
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
    // Atomic mkdir with owner-only permissions: no shared predictable scratch.
    let mut random = [0u8; 16];
    fs::File::open("/dev/urandom")
        .and_then(|mut f| f.read_exact(&mut random))
        .map_err(|e| e.to_string())?;
    let suffix = random
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect::<String>();
    let root = parent.join(format!("prove-{suffix}"));
    let mut builder = fs::DirBuilder::new();
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        builder.mode(0o700);
    }
    builder.create(&root).map_err(|e| e.to_string())?;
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
        lean::project().join("InspectProof.lean"),
        lean::project().join("InspectGoal.lean"),
        lean::project().join("ParseSidecar.lean"),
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
    let prelude = if g.prelude.is_some() {
        format!("import {import}\nopen Laser\n")
    } else {
        format!(
            "import {import}\nopen Laser\ndef goal : Prop := {}\n",
            g.statement.as_deref().unwrap()
        )
    };
    let tactic = if g.prelude.is_none() {
        tactic.replace(
            "intros",
            &witness::introductions(g.statement.as_deref().unwrap_or("")),
        )
    } else {
        tactic.into()
    };
    let check = g
        .bounds_check
        .as_ref()
        .map(|p| format!("example : {p} := by decide\n"))
        .unwrap_or_default();
    format!(
        "{prelude}\nset_option maxHeartbeats 20000\nset_option maxRecDepth 10000\n{check}theorem obligation : _root_.«goal» := by\n  {tactic}\n"
    )
}
const OMEGA_TACTIC: &str = r#"unfold _root_.«goal»
  intros
  simp only [Shallow.returns] at *
  simp (disch := (first | rfl | decide | (unfold Shallow.inBounds; decide))) only [*, Shallow.holds, Shallow.clauses_cons, Shallow.clauses_nil, Shallow.operands_nonnegative, Shallow.nonnegative, Shallow.bin, Shallow.cast, Shallow.run_builtin_one, Shallow.primitive_length, Shallow.binary_add, Shallow.binary_mul, Shallow.binary_le, Shallow.binary_eq, Shallow.equalValue_int, Shallow.checked_safe_iff, Shallow.checked_result, Shallow.run_lit_int, BEq.beq, instBEqBinOp, instBEqBinOp.beq, Shallow.run_bind, Shallow.run_pure, Shallow.run_lift, Bool.false_eq_true, Bool.true_eq_false, ite_false, ite_true, Shallow.binary_lt, Shallow.binary_sub, BinOp.ctorIdx, Nat.reduceEqDiff, decide_true, decide_false, Bool.true_and, Bool.false_and, Bool.and_true, Bool.and_false, Int.reduceLE, Int.reduceLT, Nat.reducePow, Int.reducePow, Int.reduceSub, Shallow.checked_nonnegative, Prod.mk.injEq, Except.ok.injEq, Value.bool.injEq, decide_eq_true_eq, Shallow.inBounds, IntKind.bounds] at *
  all_goals (try (
    have h_store := congrArg Prod.snd h_condition
    have h_result := congrArg Prod.fst h_condition
    dsimp only [Prod.fst] at h_result
    dsimp only [Prod.snd] at h_store
    simp only [Except.ok.injEq, Value.bool.injEq, decide_eq_true_eq] at h_result
    subst_vars))
  try simp (disch := (first | rfl | decide | (unfold Shallow.inBounds; decide))) only [*, Shallow.holds, Shallow.clauses_cons, Shallow.clauses_nil, Shallow.operands_nonnegative, Shallow.nonnegative, Shallow.bin, Shallow.cast, Shallow.run_builtin_one, Shallow.primitive_length, Shallow.binary_add, Shallow.binary_mul, Shallow.binary_le, Shallow.binary_eq, Shallow.equalValue_int, Shallow.checked_safe_iff, Shallow.checked_result, Shallow.run_lit_int, BEq.beq, instBEqBinOp, instBEqBinOp.beq, Shallow.run_bind, Shallow.run_pure, Shallow.run_lift, Bool.false_eq_true, Bool.true_eq_false, ite_false, ite_true, Shallow.binary_lt, Shallow.binary_sub, BinOp.ctorIdx, Nat.reduceEqDiff, decide_true, decide_false, Bool.true_and, Bool.false_and, Bool.and_true, Bool.and_false, Int.reduceLE, Int.reduceLT, Nat.reducePow, Int.reducePow, Int.reduceSub, Shallow.checked_nonnegative, Prod.mk.injEq, Except.ok.injEq, Value.bool.injEq, decide_eq_true_eq, Shallow.inBounds, IntKind.bounds] at *
  all_goals omega"#;

#[derive(Debug)]
struct Audit {
    proposition: String,
    axioms: Vec<String>,
    declarations: Vec<String>,
    unvalidated_functions: Vec<String>,
}
fn inspect(root: &Path, module: &str, specification: Option<&str>) -> Result<Audit, String> {
    let mut command = Command::new(lean::lake());
    command.args(["env", "lean", "--run", "InspectProof.lean", module]);
    if let Some(specification) = specification {
        command.arg(specification);
    }
    let log = lean::process(
        command
            .current_dir(lean::project())
            .env("LEAN_PATH", root)
            .env("LEAN_ABORT_ON_PANIC", "1"),
        "trusted proof inspection",
    )?;
    let json = Json::parse(log.trim()).map_err(|e| format!("inspector output: {e}"))?;
    let strings = |key| -> Result<Vec<String>, String> {
        json.get(key)
            .and_then(Json::as_array)
            .ok_or_else(|| format!("inspector missing {key}"))?
            .iter()
            .map(|v| {
                v.as_str()
                    .map(str::to_string)
                    .ok_or_else(|| "inspector expected string".into())
            })
            .collect()
    };
    Ok(Audit {
        proposition: json
            .get("proposition")
            .and_then(Json::as_str)
            .ok_or("inspector missing proposition")?
            .into(),
        axioms: strings("axioms")?,
        declarations: strings("declarations")?,
        unvalidated_functions: strings("unvalidated_functions")?,
    })
}
// Elaboration/import failures must not look like honest exhausted proof search.
fn tool_failure(a: &Attempt) -> bool {
    if a.ok || a.timed_out {
        return false;
    }
    let errors = a
        .log
        .lines()
        .filter_map(|line| {
            line.split_once("error").and_then(|(_, tail)| {
                let message = tail.strip_prefix(':').or_else(|| {
                    tail.strip_prefix('(')
                        .and_then(|tagged| tagged.split_once("):").map(|(_, message)| message))
                })?;
                Some(message.trim().replace('`', ""))
            })
        })
        .collect::<Vec<_>>();
    errors.is_empty()
        || errors.iter().any(|message| {
            ![
                "None of the hypotheses are in the supported BitVec fragment",
                "omega could not prove",
                "grind failed",
                "grind tactic failed",
                "bv_decide failed",
                "bv_decide? failed",
                "The prover found a potentially spurious counterexample",
                "simp made no progress",
                "unsolved goals",
                "no goals to be solved",
                "maximum number of heartbeats",
                "maximum recursion depth",
                "(deterministic) timeout",
                "(kernel) deep recursion detected",
                "Tactic `grind` failed",
                "Tactic `omega` failed",
                "Tactic `bv_decide` failed",
                "Tactic `bv_decide?` failed",
                "Tactic `simp` failed",
            ]
            .iter()
            .any(|expected| message.contains(expected))
        })
}
fn attempt_record(label: &str, a: &Attempt) -> Json {
    let mut r = Json::object();
    r.set("step", label);
    r.set("wall_ms", a.ms);
    r.set("timeout", a.timed_out);
    r.set("success", a.ok);
    r.set(
        "outcome",
        if tool_failure(a) {
            "tool-failure"
        } else if a.ok {
            "checked-candidate"
        } else if a.timed_out {
            "timeout"
        } else {
            "proof-search-failed"
        },
    );
    r
}
fn certificate_files(root: &Path, candidate: &Path) -> Result<Vec<PathBuf>, String> {
    let prefix = candidate
        .file_name()
        .ok_or("missing proof filename")?
        .to_str()
        .ok_or("non-UTF-8 proof filename")?;
    let prefix = format!("{prefix}-obligation-");
    let mut files = Vec::new();
    for entry in fs::read_dir(root).map_err(|e| e.to_string())? {
        let path = entry.map_err(|e| e.to_string())?.path();
        if path.extension() == Some(OsStr::new("lrat"))
            && path
                .file_name()
                .and_then(OsStr::to_str)
                .is_some_and(|n| n.starts_with(&prefix))
        {
            files.push(path);
        }
    }
    Ok(files)
}
fn native_certificate_axiom(name: &str) -> bool {
    name.strip_prefix("obligation._native.bv_decide.ax_")
        .is_some_and(|suffix| {
            !suffix.is_empty() && suffix.chars().all(|c| c.is_ascii_digit() || c == '_')
        })
}
fn accepted_axioms(xs: &[String], certificate_replayed: bool) -> bool {
    xs.iter().all(|a| {
        matches!(a.as_str(), "propext" | "Quot.sound" | "Classical.choice")
            || certificate_replayed
                && (native_certificate_axiom(a)
                    || matches!(a.as_str(), "Lean.ofReduceBool" | "Lean.trustCompiler"))
    })
}
fn json_strings(xs: &[String]) -> Json {
    Json::Array(xs.iter().cloned().map(Json::from).collect())
}
fn replay_argv(path: &str, item: &str) -> Json {
    json_strings(&["laser".into(), "test".into(), path.into(), item.into()])
}
fn compose(statuses: &[String], assumptions: &[String]) -> &'static str {
    if statuses.is_empty() {
        "unknown"
    } else if statuses.iter().any(|s| s == "counterexample") {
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
    if shallow.is_some() {
        lean::build_prelude()?;
    }
    let build_ms = build_start.elapsed().as_millis() as usize;
    let pilot = if shallow.is_some() {
        crate::test_support::reports(&c, None, None)
    } else {
        vec![]
    };
    let comparison_start = Instant::now();
    let differential = if let Some(error) = &embedding_error {
        let mut r = record("verify", &c.inputs.revision);
        r.set("status", "refused");
        r.set("reason", error.as_str());
        Ok(r)
    } else {
        (|| {
            let text = lean_emit::emit(&c.files, c.tables.as_ref().unwrap(), &c.inputs.revision)
                .map_err(|r| r.message)?;
            lean::compare(&c, &text, &pilot, &root.join("PilotComparison.lean"))
        })()
    };
    let differential = differential.unwrap_or_else(|error| {
        let mut r = record("verify", &c.inputs.revision);
        r.set("status", "invalid");
        r.set("reason", error);
        r
    });
    let agreement = lean::agreed(&differential);
    let comparison_ms = comparison_start.elapsed().as_millis() as usize;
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
            &[OsStr::new("-o"), olean.as_os_str()],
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
    let promotion_ready = validated && agreement;
    if !agreement && embedding_error.is_none() {
        embedding_error = Some(format!(
            "Lean-vs-Pilot comparison blocks promotion: {}",
            differential.to_string_compact()
        ));
    }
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
        r.set("template", g.statement.is_none());
        r.set("hypotheses_witnessed", Json::Null);
        r.set("hypotheses_witness", Json::Null);
        r.set(
            "bounds_satisfiability",
            g.bounds_check
                .as_deref()
                .map(Json::from)
                .unwrap_or(Json::Null),
        );
        r.set(
            "statement",
            g.statement.as_deref().map(Json::from).unwrap_or(Json::Null),
        );
        let mut property_dependencies = None;
        if validated && g.kind == "property" {
            let prelude = g.prelude.as_ref().ok_or("property missing specification")?;
            goals::validate_sidecar(prelude, &root)?;
            let spec_file = root.join(format!("Specification{i:03}.lean"));
            write(&spec_file, prelude)?;
            let a = run(
                &root,
                &spec_file,
                &[
                    OsStr::new("-o"),
                    spec_file.with_extension("olean").as_os_str(),
                ],
                &root.join(format!("Specification{i:03}.log")),
            )?;
            if a.ok {
                let log = lean::process(
                    Command::new(lean::lake())
                        .args([
                            "env",
                            "lean",
                            "--run",
                            "InspectProof.lean",
                            &format!("Specification{i:03}"),
                            "--goal",
                        ])
                        .current_dir(lean::project())
                        .env("LEAN_PATH", &root),
                    "property dependency inspection",
                )?;
                let audit = Json::parse(log.trim()).map_err(|e| format!("property audit: {e}"))?;
                r.set(
                    "statement",
                    audit.get("proposition").cloned().unwrap_or(Json::Null),
                );
                let ids = audit
                    .get("source_functions")
                    .and_then(Json::as_array)
                    .ok_or("missing property dependencies")?;
                let mut defs = Vec::new();
                for id in ids {
                    let n = id
                        .as_i64()
                        .and_then(|n| u32::try_from(n).ok())
                        .ok_or("invalid property function identity")?;
                    if n as usize >= c.tables.as_ref().unwrap().defs.len() {
                        return Err("unknown property function identity".into());
                    }
                    defs.push(laser_sema::DefId(n));
                }
                property_dependencies = Some(defs);
            }
        }
        let (covered, coverage) =
            coverage::coverage(&c, g, &pilot, property_dependencies.as_deref());
        r.set("coverage", coverage);
        let mut status = if !promotion_ready || !covered || g.reason.starts_with("E_UNSUPPORTED") {
            "unsupported"
        } else {
            "unknown"
        };
        let mut step = "none".to_string();
        let mut attempts = Vec::new();
        let mut deps = Vec::new();
        let mut assumptions = g.assumptions.clone();
        let mut reason = embedding_error.as_deref().unwrap_or(&g.reason).to_string();
        if promotion_ready && !covered {
            reason = "Pilot coverage blocks promotion: the required site, performed operation, loop back edge, or goal dependency/static callee was not executed; see coverage".into();
        }
        let failure = pilot.iter().find(|p| {
            promotion_ready
                && g.kind == "test-case"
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
                let mut replay_coverage = r.get("coverage").cloned().unwrap();
                replay_coverage.set("status", "covered-by-replay");
                replay_coverage.set("scope", "The failing source test was replayed exactly; static callees on unexecuted paths are not required for this counterexample.");
                r.set("coverage", replay_coverage);
                step = "Pilot-replay".into();
                r.set("counterexample", original);
                r.set("replay_argv", replay_argv(path, &g.item));
                reason = "The original source test fails reproducibly under Pilot; no model-only counterexample is promoted.".into();
            }
        }
        if promotion_ready && g.statement.is_some() && status == "unknown" {
            let specification = format!("Specification{i:03}");
            let proof_import = if let Some(prelude) = &g.prelude {
                goals::validate_sidecar(prelude, &root)?;
                let spec_file = root.join(format!("{specification}.lean"));
                write(&spec_file, prelude)?;
                let a = run(
                    &root,
                    &spec_file,
                    &[
                        OsStr::new("-o"),
                        spec_file.with_extension("olean").as_os_str(),
                    ],
                    &root.join(format!("{specification}.log")),
                )?;
                attempts.push(attempt_record("specification", &a));
                if !a.ok {
                    status = "unsupported";
                    reason = "tool-failure compiling sidecar specification".into();
                } else {
                    let proposition = lean::process(
                        Command::new(lean::lake())
                            .args(["env", "lean", "--run", "InspectGoal.lean", &specification])
                            .current_dir(lean::project())
                            .env("LEAN_PATH", &root),
                        "elaborated sidecar proposition",
                    )?;
                    let proposition = Json::parse(proposition.trim())
                        .map_err(|e| format!("goal inspector: {e}"))?;
                    r.set("statement", proposition);
                }
                specification.as_str()
            } else {
                import
            };
            let tactics = [
                (
                    "grind",
                    "grind [_root_.«goal», Shallow.binary_add, Shallow.binary_sub, Shallow.binary_mul, Shallow.checked_safe_iff, Shallow.inBounds, IntKind.bounds]",
                ),
                ("omega", OMEGA_TACTIC),
                ("bv_decide", "unfold _root_.«goal»; intros; bv_decide?"),
                (
                    "simp-prelude",
                    "simp [_root_.«goal», Shallow.binary_add, Shallow.binary_sub, Shallow.binary_mul, Shallow.checked_safe_iff, Shallow.inBounds, IntKind.bounds]",
                ),
            ];
            for (label, tactic) in tactics {
                if status == "unsupported" {
                    break;
                }
                let candidate = root.join(format!("{name}-{label}.lean"));
                write(&candidate, &proof_module(g, proof_import, tactic))?;
                let a = run(
                    &root,
                    &candidate,
                    &[
                        OsStr::new("-o"),
                        candidate.with_extension("olean").as_os_str(),
                    ],
                    &root.join(format!("{name}-{label}.log")),
                )?;
                let failed_tool = tool_failure(&a);
                attempts.push(attempt_record(label, &a));
                if failed_tool {
                    status = "unsupported";
                    reason = format!(
                        "tool-failure: see {}",
                        root.join(format!("{name}-{label}.log")).display()
                    );
                    break;
                }
                if !a.ok {
                    continue;
                }
                // A fresh root and candidate-specific certificate identity replace
                // all suggestions from untrusted stdout/warnings.
                let mut final_tactic = tactic.to_string();
                let mut certificate_replayed = false;
                if label == "bv_decide" {
                    let certificates = certificate_files(&root, &candidate)?;
                    if certificates.len() > 1 {
                        status = "unsupported";
                        reason = "ambiguous SAT certificates".into();
                        break;
                    }
                    let replay_tactic = match certificates.first() {
                        Some(path) => format!(
                            "bv_check {}",
                            lean_emit::string(path.to_str().ok_or("non-UTF-8 certificate path")?)
                        ),
                        None => "bv_normalize".into(),
                    };
                    final_tactic = format!("unfold _root_.«goal»; intros; {replay_tactic}");
                    write(&candidate, &proof_module(g, proof_import, &final_tactic))?;
                    let replay = run(
                        &root,
                        &candidate,
                        &[
                            OsStr::new("-o"),
                            candidate.with_extension("olean").as_os_str(),
                        ],
                        &root.join(format!("{name}-certificate.log")),
                    )?;
                    attempts.push(attempt_record("certificate-replay", &replay));
                    if !replay.ok {
                        if tool_failure(&replay) {
                            status = "unsupported";
                            reason = "tool-failure in certificate replay".into();
                            break;
                        }
                        continue;
                    }
                    certificate_replayed = !certificates.is_empty();
                    r.set("certificate_replayed", certificate_replayed);
                    r.set("normalization_replayed", !certificate_replayed);
                }
                let module = candidate
                    .file_stem()
                    .and_then(OsStr::to_str)
                    .ok_or("non-UTF-8 proof module name")?;
                let audit = match inspect(
                    &root,
                    module,
                    g.prelude.as_ref().map(|_| specification.as_str()),
                ) {
                    Ok(audit) => audit,
                    Err(error) => {
                        attempts.last_mut().unwrap().set("outcome", "tool-failure");
                        status = "unsupported";
                        reason = format!("tool-failure: {error}");
                        break;
                    }
                };
                if !audit.unvalidated_functions.is_empty() {
                    status = "unsupported";
                    reason = format!(
                        "unvalidated-shallow-function: {}",
                        audit.unvalidated_functions.join(", ")
                    );
                    break;
                }
                r.set("statement", audit.proposition.as_str());
                let elaborated_statement = audit.proposition.clone();
                let Audit {
                    axioms: xs,
                    declarations,
                    ..
                } = audit;
                deps = xs;
                if !accepted_axioms(&deps, certificate_replayed) {
                    reason = "Proof rejected: unapproved axiom dependency from trusted compiled-module inspection".into();
                    continue;
                }
                if g.prelude.is_some() {
                    assumptions.extend(
                        declarations
                            .into_iter()
                            .map(|n| format!("external specification declaration: {n}")),
                    );
                }
                for axiom in deps.iter().filter(|name| {
                    native_certificate_axiom(name)
                        || matches!(name.as_str(), "Lean.ofReduceBool" | "Lean.trustCompiler")
                }) {
                    assumptions.push(format!("Lean code generator/native LRAT checker: {axiom}"));
                }
                assumptions.push("trusted Rust parser/resolver/checker".into());
                if g.bounds_check.is_some() {
                    assumptions.push(format!(
                        "operand-bounds({}:{}); unproved source-range premises, including host lengths",
                        g.span.file.0, g.span.start
                    ));
                }
                assumptions.push("shallow-adequacy(nonliteral constructs); per-test native_decide corpus validation only".into());
                assumptions.push(AGREEMENT_SCOPE.into());
                let (witnessed, witness, checks) =
                    witness::check(&root, &name, g, proof_import, &elaborated_statement)?;
                attempts.extend(checks);
                r.set("hypotheses_witnessed", witnessed);
                r.set(
                    "hypotheses_witness",
                    witness.as_deref().map(Json::from).unwrap_or(Json::Null),
                );
                if !witnessed {
                    reason = "A proof candidate was checked, but no concrete store witnessing all its hypotheses was certified; obligation remains unknown.".into();
                    break;
                }
                status = "proved-under";
                step = label.into();
                // Keep a sorry-free corpus artifact; the editable template survives.
                write(
                    &root.join(format!("{name}-proved.lean")),
                    &proof_module(g, proof_import, &final_tactic),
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
        if promotion_ready {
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
    summary.set("pilot_agreement", agreement);
    summary.set("pilot_comparison", differential);
    summary.set("comparison_scope", AGREEMENT_SCOPE);
    summary.set("comparison_ms", comparison_ms);
    if let Some(error) = &embedding_error {
        summary.set("reason", error.as_str());
    }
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
    summary.set("trusted_base","Lean kernel; trusted compiled-module inspector; Lean code generator for corpus native_decide/bv_check; Rust front end and extraction; value/store/prelude primitives. No compiler/runtime refinement claimed.");
    summary.set("agent_hook", "agent-with-proof-corpus (not implemented)");
    let mut evidence = results
        .iter()
        .map(Json::to_string_compact)
        .collect::<Vec<_>>();
    evidence.push(summary.to_string_compact());
    write(&root.join("evidence.jsonl"), &(evidence.join("\n") + "\n"))?;
    out.emit(summary);
    Ok(
        if !promotion_ready || all_statuses.iter().any(|s| s == "unsupported") {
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
    fn unequal_package_comparison_blocks_every_obligation() {
        let path = lean::project().join("corpus/finite_frame_budget.lsr");
        let mut bytes = Vec::new();
        assert_eq!(
            execute(path.to_str().unwrap(), &mut Output::new(&mut bytes, false)).unwrap(),
            2
        );
        let records = String::from_utf8(bytes)
            .unwrap()
            .lines()
            .map(|s| Json::parse(s).unwrap())
            .collect::<Vec<_>>();
        let summary = records.last().unwrap();
        assert_eq!(
            summary.get("status").and_then(Json::as_str),
            Some("unsupported")
        );
        assert_eq!(
            summary
                .get("pilot_comparison")
                .unwrap()
                .get("test")
                .and_then(Json::as_str),
            Some("finite recursion exceeds model frame budget")
        );
        assert_eq!(summary.get("proved-under").and_then(Json::as_i64), Some(0));
        assert_eq!(summary.get("proved").and_then(Json::as_i64), Some(0));
        for r in &records {
            assert_eq!(r.get("status").and_then(Json::as_str), Some("unsupported"));
        }
    }
    #[test]
    fn shallow_refusal_is_the_promotion_reason() {
        let path = lean::project().join("corpus/coverage_shallow_refusal.lsr");
        let mut bytes = Vec::new();
        assert_eq!(
            execute(path.to_str().unwrap(), &mut Output::new(&mut bytes, false)).unwrap(),
            2
        );
        let records = String::from_utf8(bytes)
            .unwrap()
            .lines()
            .map(|line| Json::parse(line).unwrap())
            .collect::<Vec<_>>();
        let profile = records.last().unwrap();
        assert!(
            profile
                .get("reason")
                .and_then(Json::as_str)
                .unwrap()
                .contains("shallow floating-point")
        );
        assert_eq!(
            profile
                .get("pilot_comparison")
                .unwrap()
                .get("status")
                .and_then(Json::as_str),
            Some("refused")
        );
        assert_eq!(profile.get("proved-under").and_then(Json::as_i64), Some(0));
    }
    #[test]
    fn justified_key_encoder_subtraction_has_a_kernel_checked_proof_and_witness() {
        lean::test_prelude();
        let c = lean::load(
            lean::project()
                .join("../examples/key_encoder")
                .to_str()
                .unwrap(),
        )
        .unwrap();
        let gs = goals::collect(&c);
        let g = gs
            .iter()
            .find(|g| {
                g.item == "encode"
                    && g.kind == "trap-site"
                    && c.inputs.sources.get(g.span.file).slice(g.span) == "(7 - i)"
            })
            .unwrap();
        assert!(g.bounds_check.is_none());
        let root = fresh().unwrap();
        let file = root.join("KeySubtraction.lean");
        write(&file, &proof_module(g, "Laser", OMEGA_TACTIC)).unwrap();
        let proof = run(&root, &file, &[], &root.join("key.log")).unwrap();
        assert!(proof.ok, "{}", proof.log);
        assert!(
            witness::check(&root, "KeySubtraction", g, "Laser", "")
                .unwrap()
                .0
        );
    }
    // Exercise the inspector independently of the parser: a missed command
    // must still fail kernel replay, and proof auxiliaries cannot hide specs.
    #[test]
    fn kernel_replay_and_dependency_boundary_regressions() {
        lean::test_prelude();
        let c = lean::load(
            lean::project()
                .join("proof-fixtures/Uncalled.lsr")
                .to_str()
                .unwrap(),
        )
        .unwrap();
        let root = fresh().unwrap();
        let compile = |name: &str, source: &str| {
            let file = root.join(format!("{name}.lean"));
            write(&file, source).unwrap();
            // These are compiler/inspector controls, not budgeted proof search.
            // Machine contention must not turn an honest fixture into a failure.
            let log = lean::process(
                Command::new(lean::lake())
                    .args(["env", "lean", "-o"])
                    .arg(file.with_extension("olean"))
                    .arg(&file)
                    .current_dir(lean::project())
                    .env("LEAN_PATH", &root),
                name,
            )
            .unwrap();
            write(&root.join(format!("{name}.log")), &log).unwrap();
        };
        // Supply the reviewer's elaborator APIs in the trusted baseline so
        // the exact forgery can elaborate before independent kernel replay.
        compile(
            "ShallowProgram",
            &lean_emit::emit_shallow(&c.files, c.tables.as_ref().unwrap(), "fixture")
                .unwrap()
                .replacen("import Laser", "import Laser\nimport Lean", 1),
        );
        compile(
            "Specification",
            include_str!("../../../semantics/proof-fixtures/ReservedDeclaration.lean"),
        );
        compile(
            "Honest",
            "import Specification\ntheorem obligation : goal := True.intro\n",
        );
        let audit = inspect(&root, "Honest", Some("Specification")).unwrap();
        assert!(audit.declarations.iter().any(|n| n == "obligation.spec"));
        assert_eq!(audit.proposition, "obligation.spec");
        assert!(audit.unvalidated_functions.is_empty());
        let forged = format!(
            "{}\ntheorem obligation : _root_.«goal» := by grind\n",
            include_str!("../../../semantics/proof-fixtures/Forge.lean")
        );
        compile("Forge", &forged);
        assert!(
            inspect(&root, "Forge", None)
                .unwrap_err()
                .contains("replaying declaration")
        );
        // Force an explicit dependency on an uncalled function (g).
        compile(
            "Unvalidated",
            "import ShallowProgram\ndef goal : Prop := source_g = source_g\ntheorem obligation : goal := rfl\n",
        );
        assert!(
            !inspect(&root, "Unvalidated", None)
                .unwrap()
                .unvalidated_functions
                .is_empty()
        );
        compile(
            "InspectProof",
            &fs::read_to_string(lean::project().join("InspectProof.lean")).unwrap(),
        );
        let missing = root.join("MissingDependency.lean");
        write(
            &missing,
            include_str!("../../../semantics/proof-fixtures/MissingDependency.lean"),
        )
        .unwrap();
        let error = lean::process(
            Command::new(lean::lake())
                .args(["env", "lean"])
                .arg(&missing)
                .current_dir(lean::project())
                .env("LEAN_PATH", &root),
            "missing dependency control",
        )
        .unwrap_err();
        assert!(error.contains("missing proof dependency"), "{error}");
        // Warnings resembling suggestions cannot supply the replay tactic.
        compile(
            "WarningSpecification",
            include_str!("../../../semantics/proof-fixtures/WarningReplay.lean"),
        );
        let candidate = root.join("Certificate.lean");
        write(&candidate, "import WarningSpecification\ntheorem obligation : goal := by\n  unfold goal; intros; bv_decide?\n").unwrap();
        let log = lean::process(
            Command::new(lean::lake())
                .args(["env", "lean", "-o"])
                .arg(candidate.with_extension("olean"))
                .arg(&candidate)
                .current_dir(lean::project())
                .env("LEAN_PATH", &root),
            "certificate fixture",
        )
        .unwrap();
        write(&root.join("sat.log"), &log).unwrap();
        let certificates = certificate_files(&root, &candidate).unwrap();
        assert_eq!(certificates.len(), 1, "{log}");
        let tactic = format!(
            "unfold goal; intros; bv_check {}",
            lean_emit::string(certificates[0].to_str().unwrap())
        );
        compile(
            "Certificate",
            &format!("import WarningSpecification\ntheorem obligation : goal := by\n  {tactic}\n"),
        );
        let audit = inspect(&root, "Certificate", Some("WarningSpecification")).unwrap();
        assert!(accepted_axioms(&audit.axioms, true), "{:?}", audit.axioms);
    }
    #[test]
    #[cfg(unix)]
    fn non_utf8_compiler_output_path_does_not_panic() {
        use std::os::unix::ffi::OsStringExt;
        let root = fresh().unwrap();
        let file = root.join("PathControl.lean");
        write(&file, "def pathControl : Nat := 1\n").unwrap();
        let olean = root.join(std::ffi::OsString::from_vec(
            b"non-utf8-\xff.olean".to_vec(),
        ));
        // Lean may refuse this host path; Rust must preserve OsStr and report
        // the tool outcome instead of panicking before the compiler starts.
        let _ = run(
            &root,
            &file,
            &[OsStr::new("-o"), olean.as_os_str()],
            &root.join("path.log"),
        )
        .unwrap();
    }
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
        assert_eq!(compose(&[], &[]), "unknown");
    }
    #[test]
    #[cfg(unix)]
    fn scratch_directories_are_fresh_and_private() {
        use std::os::unix::fs::PermissionsExt;
        let a = fresh().unwrap();
        let b = fresh().unwrap();
        assert_ne!(a, b);
        assert_eq!(
            fs::metadata(&a).unwrap().permissions().mode() & 0o777,
            0o700
        );
        assert_eq!(
            fs::metadata(&b).unwrap().permissions().mode() & 0o777,
            0o700
        );
    }
    #[test]
    fn only_replayed_certificates_may_trust_native_checking() {
        for axiom in [
            "sorryAx",
            "fabricated",
            "Lean.ofReduceBool",
            "Lean.trustCompiler",
            "obligation._native.bv_decide.ax_1_5",
        ] {
            assert!(!accepted_axioms(&[axiom.into()], false));
        }
        assert!(!accepted_axioms(&["sorryAx".into()], true));
        assert!(accepted_axioms(
            &["obligation._native.bv_decide.ax_1_5".into()],
            true
        ));
    }
    #[test]
    fn replay_arguments_preserve_spaces_and_shell_metacharacters() {
        assert_eq!(
            replay_argv("a package's path", "a b"),
            Json::parse(r#"["laser","test","a package's path","a b"]"#).unwrap()
        );
    }
    #[test]
    fn elaboration_errors_are_distinct_from_failed_search() {
        for (log, expected) in [
            ("x:1:1: error: unknown identifier foo", true),
            ("x:1:1: error: unknown module prefix ShallowProgram", true),
            ("x:1:1: error: omega could not prove the goal", false),
            ("x:1:1: error: unsolved goals", false),
            (
                "x:1:1: error(lean.unknownIdentifier): Unknown identifier foo\nx:2:1: error: grind failed",
                true,
            ),
            ("x:1:1: error: Tactic `grind` failed", false),
        ] {
            assert_eq!(
                tool_failure(&Attempt {
                    ok: false,
                    timed_out: false,
                    ms: 0,
                    log: log.into()
                }),
                expected,
                "{log}"
            );
        }
    }
}
