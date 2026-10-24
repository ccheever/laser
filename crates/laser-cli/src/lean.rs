//! Process boundary to the independently executable Lean semantics.
//! @ref LLP 0002#b5-budgets-and-operations — this is an opt-in asynchronous lane
use crate::{
    commands::Compilation,
    lean_emit,
    output::{Output, record},
};
use laser_core::{Diagnostic, Json};
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
};

pub(crate) fn load(path: &str) -> Result<Compilation, String> {
    let root = Path::new(path);
    let paths = if root.is_dir() && crate::input::laser_package(root) {
        crate::query_support::source_paths(root, true)?
    } else {
        vec![path.into()]
    };
    Compilation::load(&paths, true)
}
fn embedding(c: &Compilation, out: &mut Output<'_>) -> Option<String> {
    if c.errors() != 0 {
        c.diagnostics(out);
        return None;
    }
    match lean_emit::emit(&c.files, c.tables.as_ref()?, &c.inputs.revision) {
        Ok(text) => Some(text),
        Err(r) => {
            out.diagnostic(
                &Diagnostic::error(
                    "E_UNSUPPORTED",
                    r.span,
                    format!("Lean stage 0: {}", r.message),
                ),
                &c.inputs.sources,
                &c.inputs.revision,
            );
            let (tests, counts) = lean_emit::refusal_counts(&c.files, c.tables.as_ref()?);
            let mut summary = record("lean-refusals", &c.inputs.revision);
            summary.set("tests", tests);
            summary.set("refused", tests);
            summary.set(
                "scope",
                "whole package; reasons count affected test closures and may overlap",
            );
            summary.set(
                "reasons",
                Json::Array(
                    counts
                        .into_iter()
                        .map(|(reason, tests)| {
                            let mut r = Json::object();
                            r.set("construct", reason);
                            r.set("tests", tests);
                            r
                        })
                        .collect(),
                ),
            );
            out.emit(summary);
            None
        }
    }
}

pub(crate) fn emit(
    path: &str,
    destination: Option<&str>,
    shallow: bool,
    out: &mut Output<'_>,
) -> Result<i32, String> {
    let c = load(path)?;
    let text = if shallow {
        if c.errors() != 0 {
            c.diagnostics(out);
            return Ok(2);
        }
        match lean_emit::emit_shallow(&c.files, c.tables.as_ref().unwrap(), &c.inputs.revision) {
            Ok(text) => text,
            Err(r) => {
                out.diagnostic(
                    &Diagnostic::error(
                        "E_UNSUPPORTED",
                        r.span,
                        format!("Lean shallow: {}", r.message),
                    ),
                    &c.inputs.sources,
                    &c.inputs.revision,
                );
                return Ok(2);
            }
        }
    } else {
        let Some(text) = embedding(&c, out) else {
            return Ok(2);
        };
        text
    };
    if let Some(dest) = destination {
        // Do not let an output option overwrite source files or the semantics.
        let dest = Path::new(dest);
        if dest.extension().is_none_or(|x| x != "lean") {
            return Err("Lean output must have a .lean extension".into());
        }
        let mut file = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(dest)
            .map_err(|e| format!("{}: {e}", dest.display()))?;
        std::io::Write::write_all(&mut file, text.as_bytes()).map_err(|e| e.to_string())?;
        let mut r = record("lean", &c.inputs.revision);
        r.set("file", dest.to_string_lossy().as_ref());
        out.emit(r);
    } else {
        out.text(text.trim_end());
    }
    Ok(0)
}
pub(crate) fn project() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../semantics")
}
pub(crate) fn lake() -> PathBuf {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .map(|p| p.join(".elan/bin/lake"))
        .filter(|p| p.is_file())
        .unwrap_or_else(|| "lake".into())
}
pub(crate) fn process(command: &mut Command, action: &str) -> Result<String, String> {
    let output = command.output().map_err(|e| format!("{action}: {e}"))?;
    if !output.status.success() {
        return Err(format!(
            "{action}:\n{}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        ));
    }
    String::from_utf8(output.stdout).map_err(|e| e.to_string())
}

pub(crate) fn verify(path: &str, out: &mut Output<'_>) -> Result<i32, String> {
    let c = load(path)?;
    let Some(text) = embedding(&c, out) else {
        return Ok(2);
    };
    let root = project();
    process(
        Command::new(lake()).arg("build").current_dir(&root),
        "building Laser semantics",
    )?;
    let dir = root.join(".generated");
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let file = dir.join(format!("Verify-{}.lean", std::process::id()));
    fs::write(&file, &text).map_err(|e| e.to_string())?;
    let output = process(
        Command::new(lake())
            .args(["env", "lean", "--run"])
            .arg(&file)
            .current_dir(&root),
        "running Laser semantics",
    )?;
    let lean = output
        .lines()
        .map(Json::parse)
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| format!("invalid Lean observation: {e:?}"))?;
    let pilot = crate::test_support::reports(&c, None, None)
        .iter()
        .map(|r| portable(&c, r))
        .collect::<Result<Vec<_>, _>>()?;
    let count = lean.len().max(pilot.len());
    let mut equal: usize = 0;
    let mut divergent: usize = 0;
    let mut unknown: usize = 0;
    let mut first = None;
    for i in 0..count {
        let a = pilot.get(i);
        let b = lean.get(i);
        if a.map(crate::conformance::normalize) != b.map(crate::conformance::normalize)
            || b.is_some_and(|j| {
                matches!(
                    j.get("status").and_then(Json::as_str),
                    Some("unknown" | "invalid")
                )
            })
        {
            if b.is_some_and(|j| j.get("status").and_then(Json::as_str) == Some("unknown")) {
                unknown += 1;
            } else {
                divergent += 1;
            }
            first.get_or_insert(i);
        } else {
            equal += 1;
        }
    }
    let mut r = record("verify", &c.inputs.revision);
    r.set(
        "status",
        if divergent > 0 {
            "divergent"
        } else if unknown > 0 {
            "unknown"
        } else {
            "equal"
        },
    );
    r.set("count", count);
    r.set("equal", equal);
    r.set("divergent", divergent);
    r.set("unknown", unknown);
    if let Some(i) = first {
        r.set("index", i);
        r.set("pilot", pilot.get(i).cloned().unwrap_or(Json::Null));
        r.set("lean", lean.get(i).cloned().unwrap_or(Json::Null));
        r.set("embedding", file.to_string_lossy().as_ref());
        out.emit(r);
        return Ok(1);
    }
    out.emit(r);
    let _ = fs::remove_file(file);
    Ok(0)
}

pub(crate) fn portable(c: &Compilation, report: &laser_pilot::TestReport) -> Result<Json, String> {
    let mut r = record("test", &c.inputs.revision);
    r.set("name", report.name.as_str());
    r.set("status", report.status.as_str());
    r.set("code", Json::Null);
    r.set("values", Json::Array(vec![]));
    let trap = report
        .trace
        .iter()
        .find(|j| j.get("kind").and_then(Json::as_str) == Some("trap"));
    let Some(trap) = trap else {
        return Ok(r);
    };
    let code = trap.get("code").cloned().unwrap_or(Json::Null);
    r.set("code", code.clone());
    if code.as_str() != Some("E_ASSERT_FAILED") {
        return Ok(r);
    }
    let values = report
        .assertion_values
        .clone()
        .ok_or("Pilot failed assertion has no positional operand evidence; comparison unknown")?;
    r.set("values", Json::Array(values));
    Ok(r)
}

#[cfg(test)]
mod tests;
