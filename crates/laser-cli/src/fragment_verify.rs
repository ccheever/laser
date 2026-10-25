// @ref LLP 0002.003#4-sequence-gates-and-cost — IR execution, separate from stage-0 verification
use super::*;
#[path = "fragment_directed.rs"]
mod directed;
use laser_syntax::ast::{FnBody, ItemKind};
use std::{collections::BTreeMap, process::Command};

struct Case {
    directed: bool,
    expected_failure: Option<Json>,
    name: String,
    input: String,
    output: LexOut,
    tokens: Vec<Token>,
    refusals: Vec<Refusal>,
}

fn integer(j: &Json, name: &str) -> Result<usize, String> {
    j.get(name)
        .and_then(Json::as_i64)
        .and_then(|n| usize::try_from(n).ok())
        .ok_or_else(|| format!("missing/noninteger fragment observation field {name}: {j:?}"))
}
fn token(j: &Json) -> Result<Token, String> {
    Ok(Token {
        start: integer(j, "start")?
            .try_into()
            .map_err(|_| "token start overflow")?,
        end: integer(j, "end")?
            .try_into()
            .map_err(|_| "token end overflow")?,
        line: integer(j, "line")?
            .try_into()
            .map_err(|_| "token line overflow")?,
        col_kind: integer(j, "col_kind")?
            .try_into()
            .map_err(|_| "token col_kind overflow")?,
    })
}
fn refusal(j: &Json) -> Result<Refusal, String> {
    Ok(Refusal {
        id: integer(j, "id")?
            .try_into()
            .map_err(|_| "refusal id overflow")?,
        line: integer(j, "line")?
            .try_into()
            .map_err(|_| "refusal line overflow")?,
        col: integer(j, "col")?
            .try_into()
            .map_err(|_| "refusal col overflow")?,
    })
}
fn fixture_paths() -> Result<BTreeMap<String, PathBuf>, String> {
    let root = validator().join("../ladder/02-lexer/fixtures");
    let mut paths = BTreeMap::new();
    for split in ["public", "withheld"] {
        for e in fs::read_dir(root.join(split)).map_err(|e| e.to_string())? {
            let p = e.map_err(|e| e.to_string())?.path();
            if p.extension().is_some_and(|s| s == "exact") {
                paths.insert(
                    format!(
                        "fragment.golden:{split}/{}",
                        p.file_stem().unwrap().to_string_lossy()
                    ),
                    p,
                );
            }
        }
    }
    if paths.len() != 32 {
        return Err(format!("expected 32 goldens, found {}", paths.len()));
    }
    Ok(paths)
}

/// Instrument only host setup, after lex_spans has returned. Each token/refusal
/// has its own event so Pilot's bounded inspection cannot truncate long prefixes.
fn pilot(c: &Compilation, goldens: &BTreeMap<String, PathBuf>) -> Result<Vec<Case>, String> {
    let sample = c
        .files
        .iter()
        .flat_map(|f| &f.items)
        .find_map(|i| match &i.kind {
            ItemKind::Fn(f) if f.name.name == "sample" => Some(f),
            _ => None,
        })
        .ok_or("fragment verification needs the projection-port sample host wrapper")?;
    let FnBody::Block(body) = &sample.body else {
        return Err("sample wrapper has no body".into());
    };
    let last = body.stmts.last().ok_or("empty sample wrapper")?;
    let insertion = "trace_value((\"fragment.begin\", src, out))\n if out.nref == 0 {\n for j in 0..out.ntok {\n trace_value((\"fragment.token\", toks[j]))\n }\n } else {\n for j in 0..out.nref {\n trace_value((\"fragment.refusal\", refs[j]))\n }\n }\n trace_value((\"fragment.end\", 0))\n ";
    let mut sources = laser_core::SourceMap::new();
    for s in c.inputs.sources.files() {
        let mut text = s.text.clone();
        if s.id == last.span.file {
            text.insert_str(last.span.start as usize, insertion);
        }
        if s.id == c.inputs.sources.files()[0].id {
            for (name, p) in goldens {
                let input = fs::read_to_string(p).map_err(|e| e.to_string())?;
                let input = laser_string(&input)?;
                text.push_str(&format!(
                    "\ntest {} {{\n let (out, toks, refs) = sample({input})\n}}\n",
                    laser_string(name)?
                ));
            }
        }
        sources.add(s.path.clone(), text);
    }
    let inputs = crate::input::Inputs {
        sources,
        in_memory: false,
        paths: c.inputs.paths.clone(),
        canonical_paths: c.inputs.canonical_paths.clone(),
        revision: c.inputs.revision.clone(),
    };
    let instrumented = Compilation::from_inputs(inputs, true)?;
    if instrumented.errors() > 0 {
        return Err(format!(
            "fragment host instrumentation failed checking: {:?}",
            instrumented.check_diags.items
        ));
    }
    let reports = laser_pilot::run_tests(
        &instrumented.files,
        instrumented.tables.as_ref().unwrap(),
        None,
    );
    if reports.len() != 65 {
        return Err(format!(
            "expected 28 projection ports + 5 directed + 32 goldens, found {} tests",
            reports.len()
        ));
    }
    let mut cases = vec![];
    for report in reports {
        if report.status != "passed" {
            return Err(format!(
                "Pilot {}: {} {:?}",
                report.name, report.status, report.message
            ));
        }
        if report.name == directed::SCALAR_TEST {
            cases.push(Case {
                directed: true,
                expected_failure: None,
                name: report.name,
                input: String::new(),
                output: LexOut::default(),
                tokens: vec![],
                refusals: vec![],
            });
            continue;
        }
        let mut active: Option<Case> = None;
        for event in &report.trace {
            let Some(v) = event.get("value").and_then(Json::as_array) else {
                continue;
            };
            match v.first().and_then(Json::as_str) {
                Some("fragment.begin") => {
                    if active.is_some() || v.len() != 3 {
                        return Err("nested/malformed fragment sample event".into());
                    }
                    active = Some(Case {
                        directed: false,
                        expected_failure: None,
                        name: report.name.clone(),
                        input: v[1].as_str().ok_or("missing sample input")?.into(),
                        output: LexOut {
                            ntok: integer(&v[2], "ntok")?,
                            nref: integer(&v[2], "nref")?,
                            consumed: integer(&v[2], "consumed")?,
                        },
                        tokens: vec![],
                        refusals: vec![],
                    });
                }
                Some("fragment.token") => active
                    .as_mut()
                    .ok_or("token before sample")?
                    .tokens
                    .push(token(&v[1])?),
                Some("fragment.refusal") => active
                    .as_mut()
                    .ok_or("refusal before sample")?
                    .refusals
                    .push(refusal(&v[1])?),
                Some("fragment.end") => {
                    let case = active.take().ok_or("end before sample")?;
                    if case.tokens.len()
                        != if case.output.nref == 0 {
                            case.output.ntok
                        } else {
                            0
                        }
                        || case.refusals.len() != case.output.nref
                    {
                        return Err("incomplete Pilot observation prefix".into());
                    }
                    cases.push(case);
                }
                _ => (),
            }
        }
        if active.is_some() || !cases.iter().any(|c| c.name == report.name) {
            return Err(format!(
                "{}: missing complete sample observation",
                report.name
            ));
        }
    }
    if cases.iter().filter(|c| c.name == "benchmark").count() != 40 {
        return Err("benchmark must make 40 actual lexer calls".into());
    }
    Ok(cases)
}

fn laser_string(s: &str) -> Result<String, String> {
    if s.chars()
        .any(|c| c.is_control() && !matches!(c, '\n' | '\t' | '\r'))
    {
        return Err(
            "fixture contains a control character without an admitted Laser string escape".into(),
        );
    }
    Ok(Json::from(s).to_string_compact())
}
pub(super) fn fresh_directory() -> Result<PathBuf, String> {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    loop {
        let p = std::env::temp_dir().join(format!(
            "laser-fragment-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        match fs::create_dir(&p) {
            Ok(()) => return Ok(p),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => (),
            Err(e) => return Err(e.to_string()),
        }
    }
}

pub(super) fn verify(path: &str, out: &mut Output<'_>) -> Result<i32, String> {
    let c = crate::lean::load(path)?;
    let Some(mut snapshot) = generate(&c, "lex_spans", out)? else {
        return Ok(2);
    };
    let goldens = fixture_paths()?;
    let cases = pilot(&c, &goldens)?;
    let directed_modules = directed::modules(&c)?;
    let dir = fresh_directory()?;
    for (name, text) in snapshot.modules.iter().chain(directed_modules.iter()) {
        fs::write(dir.join(name), text).map_err(|e| e.to_string())?;
    }
    fs::write(dir.join("Verify.lean"), lean_runner(&cases)).map_err(|e| e.to_string())?;
    fs::write(
        dir.join("pilot.jsonl"),
        cases
            .iter()
            .enumerate()
            .map(|(i, case)| observation(i, case).to_string_compact() + "\n")
            .collect::<String>(),
    )
    .map_err(|e| e.to_string())?;
    let changes = differences(&snapshot, &Path::new(path).join("ir"))?;
    let required = [
        "FragmentV1Eval.lean",
        "FragmentV1Exec.lean",
        "FragmentV1Check.lean",
        "FragmentV1Relation.lean",
    ];
    let missing = required
        .iter()
        .filter(|name| !validator().join("Validator/Showcase").join(name).is_file())
        .copied()
        .collect::<Vec<_>>();
    let mut summary = record("verify-fragment", &c.inputs.revision);
    summary.set("runner", dir.join("Verify.lean").to_string_lossy().as_ref());
    summary.set("count", 65usize);
    summary.set("directed", 5usize);
    summary.set("ports", 28usize);
    summary.set("goldens", 32usize);
    summary.set("calls", cases.len());
    if !missing.is_empty() || !changes.is_empty() {
        summary.set(
            "status",
            if !changes.is_empty() {
                "stale"
            } else {
                "missing"
            },
        );
        summary.set(
            "missing",
            Json::Array(missing.iter().map(|s| Json::from(*s)).collect()),
        );
        summary.set(
            "differences",
            Json::Array(changes.into_iter().map(Json::from).collect()),
        );
        summary.set("equal", 0usize);
        summary.set("unknown", 65usize);
        out.emit(summary);
        return Ok(1);
    }
    crate::lean::process(
        Command::new(crate::lean::lake())
            .args(["build", "Validator.Showcase.FragmentV1Relation"])
            .current_dir(validator()),
        "building fragment interpreter",
    )?;
    snapshot.modules.extend(directed_modules);
    for name in snapshot.modules.keys() {
        crate::lean::process(
            Command::new(crate::lean::lake())
                .args(["env", "lean", "-R"])
                .arg(&dir)
                .arg("-o")
                .arg(dir.join(name).with_extension("olean"))
                .arg(dir.join(name))
                .env("LEAN_PATH", &dir)
                .current_dir(validator()),
            "elaborating fragment terms",
        )?;
    }
    let result = crate::lean::process(
        Command::new(crate::lean::lake())
            .args(["env", "lean", "-R"])
            .arg(&dir)
            .arg("--run")
            .arg(dir.join("Verify.lean"))
            .env("LEAN_PATH", &dir)
            .current_dir(validator()),
        "running fragment IR",
    )?;
    fs::write(dir.join("lean.jsonl"), &result).map_err(|e| e.to_string())?;
    let actual = result
        .lines()
        .map(Json::parse)
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| format!("invalid fragment runner JSON: {e:?}"))?;
    let (equal, divergent, unknown) = compare(&cases, &actual, &goldens, out, &c.inputs.revision)?;
    summary.set(
        "status",
        if equal == 65 && divergent == 0 && unknown == 0 {
            "equal"
        } else {
            "failed"
        },
    );
    summary.set("equal", equal);
    summary.set("divergent", divergent);
    summary.set("unknown", unknown);
    out.emit(summary);
    Ok(i32::from(equal != 65 || divergent != 0 || unknown != 0))
}

fn observation(index: usize, case: &Case) -> Json {
    let mut j = case.expected_failure.clone().unwrap_or_else(Json::object);
    j.set("index", index);
    if case.expected_failure.is_some() {
        return j;
    }
    j.set("status", "ok");
    if case.directed {
        return j;
    }
    j.set("ntok", case.output.ntok);
    j.set("nref", case.output.nref);
    j.set("consumed", case.output.consumed);
    j.set(
        "tokens",
        Json::Array(
            case.tokens
                .iter()
                .map(|t| {
                    Json::Array(
                        [t.start, t.end, t.line, t.col_kind]
                            .into_iter()
                            .map(|n| Json::from(n as i64))
                            .collect(),
                    )
                })
                .collect(),
        ),
    );
    j.set(
        "refusals",
        Json::Array(
            case.refusals
                .iter()
                .map(|r| {
                    Json::Array(
                        [r.id, r.line, r.col]
                            .into_iter()
                            .map(|n| Json::from(n as i64))
                            .collect(),
                    )
                })
                .collect(),
        ),
    );
    j
}

fn same_observation(actual: &Json, expected: &Json) -> bool {
    match (actual, expected) {
        (Json::Object(a), Json::Object(e)) => {
            a.len() == e.len()
                && e.iter()
                    .all(|(k, v)| actual.get(k).is_some_and(|a| same_observation(a, v)))
        }
        (Json::Array(a), Json::Array(e)) => {
            a.len() == e.len() && a.iter().zip(e).all(|(a, e)| same_observation(a, e))
        }
        _ => actual == expected,
    }
}

fn project_actual(input: &str, actual: &Json) -> Result<String, String> {
    let out = LexOut {
        ntok: integer(actual, "ntok")?,
        nref: integer(actual, "nref")?,
        consumed: integer(actual, "consumed")?,
    };
    let rows = |name: &str, width: usize| -> Result<Vec<Vec<u32>>, String> {
        actual
            .get(name)
            .and_then(Json::as_array)
            .ok_or_else(|| format!("missing {name}"))?
            .iter()
            .map(|row| {
                let row = row
                    .as_array()
                    .filter(|r| r.len() == width)
                    .ok_or_else(|| format!("invalid {name} row"))?;
                row.iter()
                    .map(|n| {
                        n.as_i64()
                            .and_then(|v| u32::try_from(v).ok())
                            .ok_or_else(|| format!("invalid {name} scalar"))
                    })
                    .collect()
            })
            .collect()
    };
    let tokens = rows("tokens", 4)?
        .into_iter()
        .map(|v| Token {
            start: v[0],
            end: v[1],
            line: v[2],
            col_kind: v[3],
        })
        .collect::<Vec<_>>();
    let refusals = rows("refusals", 3)?
        .into_iter()
        .map(|v| Refusal {
            id: v[0],
            line: v[1],
            col: v[2],
        })
        .collect::<Vec<_>>();
    Ok(crate::fragment_projection::project(
        input.as_bytes(),
        out,
        &tokens,
        &refusals,
    ))
}

fn compare(
    cases: &[Case],
    actual: &[Json],
    goldens: &BTreeMap<String, PathBuf>,
    out: &mut Output<'_>,
    revision: &str,
) -> Result<(usize, usize, usize), String> {
    let mut statuses = BTreeMap::<&str, (usize, usize, Vec<Json>)>::new();
    for (i, case) in cases.iter().enumerate() {
        let expected = observation(i, case);
        let found = actual
            .iter()
            .filter(|j| j.get("index").and_then(Json::as_i64) == Some(i as i64))
            .collect::<Vec<_>>();
        let status = if found.len() != 1
            || !matches!(
                found[0].get("status").and_then(Json::as_str),
                Some("ok" | "failure")
            ) {
            2
        } else if !same_observation(found[0], &expected) {
            1
        } else {
            0
        };
        let entry = statuses.entry(&case.name).or_default();
        entry.0 = entry.0.max(status);
        entry.1 += 1;
        if found.len() == 1 && found[0].get("status").and_then(Json::as_str) == Some("failure") {
            entry.2.push(found[0].clone());
        }
        if status == 0 {
            if let Some(path) = goldens.get(&case.name) {
                let projected = project_actual(&case.input, found[0])?;
                let golden =
                    fs::read_to_string(path.with_extension("jsonl")).map_err(|e| e.to_string())?;
                if projected != golden {
                    entry.0 = 1;
                }
            }
        }
    }
    if actual.len() != cases.len() {
        return Err(format!(
            "expected {} IR observations, got {}; missing/extra observations fail verification",
            cases.len(),
            actual.len()
        ));
    }
    let (mut equal, mut divergent, mut unknown) = (0, 0, 0);
    for (name, (status, calls, failures)) in statuses {
        match status {
            0 => equal += 1,
            1 => divergent += 1,
            _ => unknown += 1,
        }
        let mut r = record("fragment-test", revision);
        r.set("name", name);
        r.set("calls", calls);
        if !failures.is_empty() {
            r.set("failures", Json::Array(failures));
        }
        r.set("status", ["equal", "divergent", "unknown"][status]);
        out.emit(r);
    }
    Ok((equal, divergent, unknown))
}

fn lean_runner(cases: &[Case]) -> String {
    let inputs = cases
        .iter()
        .enumerate()
        .map(|(i, c)| {
            format!(
                "def input{i} : List Nat := [{}]\n",
                c.input
                    .as_bytes()
                    .iter()
                    .map(u8::to_string)
                    .collect::<Vec<_>>()
                    .join(", ")
            )
        })
        .collect::<String>();
    let runs = cases
        .iter()
        .enumerate()
        .map(|(i, c)| {
            if c.directed {
                format!("  IO.println ((FragmentRunner.observeDirected {i}).compress)\n")
            } else {
                format!(
                    "  IO.println ((FragmentRunner.observe {i} FragmentRunner.input{i}).compress)\n"
                )
            }
        })
        .collect::<String>();
    format!(
        "import Program\nimport DProgram\nimport Validator.Showcase.FragmentV1Relation\nimport Lean\n\n-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — setup supplies bytes/storage only\nset_option maxRecDepth 65536\nset_option maxHeartbeats 0\nopen Validator Validator.Showcase.FragmentV1\nnamespace FragmentRunner\n{inputs}\n{}\nend FragmentRunner\ndef main : IO Unit := do\n{runs}",
        include_str!("fragment_runner.lean")
    )
}

#[cfg(test)]
#[path = "fragment_compare_tests.rs"]
mod tests;
