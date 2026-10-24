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
            let scan = lean_emit::inventory(&c.files, c.tables.as_ref()?);
            let outside = scan.refused == 0
                && (scan.outside > 0 || r.message.starts_with("outside semantics:"));
            if outside {
                let mut status = record("verify", &c.inputs.revision);
                status.set("status", "outside");
                status.set(
                    "reason",
                    scan.reasons
                        .keys()
                        .find(|r| r.starts_with("outside semantics:"))
                        .map_or(r.message.as_str(), String::as_str),
                );
                status.set("count", scan.tests);
                status.set("equal", 0usize);
                status.set("divergent", 0usize);
                status.set("unknown", 0usize);
                out.emit(status);
            } else {
                let reason = if r.message.starts_with("outside semantics:") {
                    scan.reasons
                        .keys()
                        .find(|r| !r.starts_with("outside semantics:"))
                        .map_or(r.message.as_str(), String::as_str)
                } else {
                    &r.message
                };
                out.diagnostic(
                    &Diagnostic::error("E_UNSUPPORTED", r.span, format!("Lean stage 0: {reason}")),
                    &c.inputs.sources,
                    &c.inputs.revision,
                );
            }
            let tests = scan.tests;
            let counts = scan.reasons;
            let mut summary = record("lean-refusals", &c.inputs.revision);
            summary.set("tests", tests);
            summary.set("status", if outside { "outside" } else { "refused" });
            summary.set("embedded", scan.embedded);
            summary.set("refused", scan.refused);
            summary.set("outside", scan.outside);
            summary.set(
                "scope",
                if tests == 0 {
                    "no tests; refused/outside and reasons count source function closures and may overlap"
                } else {
                    "whole package; refused/outside and reasons count affected test closures and may overlap"
                },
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
    if !output.status.success() || !output.stderr.is_empty() {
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
    let reports = crate::test_support::reports(&c, None, None);
    let r = compare(&c, &text, &reports, &file)?;
    let equal = r.get("status").and_then(Json::as_str) == Some("equal");
    out.emit(r);
    if equal {
        let _ = fs::remove_file(file);
    }
    Ok(if equal { 0 } else { 1 })
}

// Both verification and proof promotion use this exact per-test comparison.
// The caller builds the prelude once and retains the emitted model as evidence.
pub(crate) fn compare(
    c: &Compilation,
    text: &str,
    reports: &[laser_pilot::TestReport],
    file: &Path,
) -> Result<Json, String> {
    let root = project();
    fs::write(file, text).map_err(|e| e.to_string())?;
    let output = process(
        Command::new(lake())
            .args(["env", "lean", "--run"])
            .arg(file)
            .current_dir(&root),
        "running Laser semantics",
    )?;
    let lean = output
        .lines()
        .map(Json::parse)
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| format!("invalid Lean observation: {e:?}"))?;
    let pilot = reports
        .iter()
        .map(|r| portable(c, r))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(compare_observations(
        &c.inputs.revision,
        &pilot,
        &lean,
        file,
    ))
}

pub(crate) fn agreed(r: &Json) -> bool {
    r.get("status").and_then(Json::as_str) == Some("equal")
        && r.get("count").and_then(Json::as_i64).is_some_and(|n| n > 0)
}

fn compare_observations(revision: &str, pilot: &[Json], lean: &[Json], file: &Path) -> Json {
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
    let mut r = record("verify", revision);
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
        r.set(
            "test",
            pilot
                .get(i)
                .or_else(|| lean.get(i))
                .and_then(|j| j.get("name"))
                .cloned()
                .unwrap_or(Json::Null),
        );
    }
    r
}

pub(crate) fn portable(c: &Compilation, report: &laser_pilot::TestReport) -> Result<Json, String> {
    let mut r = record("test", &c.inputs.revision);
    r.set("name", report.name.as_str());
    r.set("status", report.status.as_str());
    r.set("code", Json::Null);
    r.set("values", Json::Array(vec![]));
    let mut ids = std::collections::BTreeMap::new();
    let mut resources = Vec::new();
    let mut root = None;
    for event in &report.trace {
        if event.get("kind").and_then(Json::as_str) != Some("resource") {
            continue;
        }
        let Some(id) = event.get("id").and_then(Json::as_i64) else {
            continue;
        };
        let action = event.get("action").and_then(Json::as_str).unwrap_or("");
        if action == "open" && root.is_none() {
            root = Some(id);
            continue;
        }
        if Some(id) == root {
            continue;
        }
        if action == "open" {
            let next = ids.len();
            ids.insert(id, next);
        }
        if matches!(action, "open" | "close") {
            let ordinal = ids
                .get(&id)
                .ok_or("resource trace has close without open")?;
            let mut item = Json::object();
            item.set("action", action);
            item.set("resource", *ordinal);
            resources.push(item);
        }
    }
    r.set("resources", Json::Array(resources));
    let trap = report
        .trace
        .iter()
        .find(|j| j.get("kind").and_then(Json::as_str) == Some("trap"));
    let Some(trap) = trap else {
        return Ok(r);
    };
    let code = trap.get("code").cloned().unwrap_or(Json::Null);
    r.set("code", code.clone());
    if !matches!(
        code.as_str(),
        Some("E_ASSERT_FAILED" | "E_INVARIANT_FAILED" | "E_DECREASES_FAILED")
    ) {
        return Ok(r);
    }
    let values = report
        .assertion_values
        .clone()
        .ok_or("Pilot failed assertion has no positional operand evidence; comparison unknown")?;
    let tables = c.tables.as_ref().ok_or("missing checked tables")?;
    let mut types = None;
    let mut observe = |cond: &laser_syntax::ast::Expr| {
        use laser_syntax::ast::{BinOp, ExprKind};
        if Some(cond.span) != report.span {
            return;
        }
        let operands = match &cond.kind {
            ExprKind::Binary { op, lhs, rhs } if !matches!(op, BinOp::And | BinOp::Or) => {
                vec![lhs.as_ref(), rhs.as_ref()]
            }
            _ => vec![cond],
        };
        types = operands
            .iter()
            .map(|e| tables.ty(e.id).cloned())
            .collect::<Option<Vec<_>>>();
    };
    for (_, item) in crate::query_support::items(c) {
        crate::query_support::body(item, &mut |e| observe(e), &mut |_| {});
    }
    let types = types.ok_or("assertion has no checked operand types; comparison unknown")?;
    if values.len() != types.len() {
        return Err("assertion operand count differs; comparison unknown".into());
    }
    let mut projected = Vec::new();
    for (value, ty) in values.into_iter().zip(types) {
        projected.push(portable_value(
            value,
            &ty,
            tables,
            &Default::default(),
            &ids,
        )?);
    }
    r.set("values", Json::Array(projected));
    Ok(r)
}

// [inferred] Only the checked Number/resource types lose physical IDs. User
// records may legitimately contain fields named id, generation, fields or open.
fn portable_value(
    value: Json,
    ty: &laser_sema::Ty,
    tables: &laser_sema::Tables,
    vars: &std::collections::BTreeMap<laser_sema::DefId, laser_sema::Ty>,
    ids: &std::collections::BTreeMap<i64, usize>,
) -> Result<Json, String> {
    use laser_sema::{DefKind, Ty};
    if let Ty::Float(laser_sema::types::FloatKind::F64) = ty {
        // Format before JSON serialization loses signed zero or shortest digits.
        return match value {
            Json::Number(n) => Ok(Json::String(n.to_string())),
            Json::String(s) if matches!(s.as_str(), "NaN" | "inf" | "-inf") => Ok(Json::String(s)),
            _ => Err("float evidence truncated; comparison unknown".into()),
        };
    }
    if let Ty::Param(d) = ty {
        return if let Some(t) = vars.get(d).filter(|t| *t != ty) {
            portable_value(value, t, tables, vars, ids)
        } else {
            Err("unresolved assertion type; comparison unknown".into())
        };
    }
    if let Ty::Tuple(ts) = ty {
        if let Json::Array(xs) = value {
            if xs.len() != ts.len() {
                return Err("tuple evidence truncated; comparison unknown".into());
            }
            return xs
                .into_iter()
                .zip(ts)
                .map(|(v, t)| portable_value(v, t, tables, vars, ids))
                .collect::<Result<Vec<_>, _>>()
                .map(Json::Array);
        }
        return Err("tuple evidence truncated; comparison unknown".into());
    }
    if let Ty::View { elem, .. } | Ty::Array(_, elem) = ty {
        let Json::Array(xs) = value else {
            return Err("array evidence truncated; comparison unknown".into());
        };
        return xs
            .into_iter()
            .map(|v| portable_value(v, elem, tables, vars, ids))
            .collect::<Result<Vec<_>, _>>()
            .map(Json::Array);
    }
    let Ty::Adt { def, args } = ty else {
        return Ok(value);
    };
    let info = tables.def(*def);
    if info.name == "Number" && info.span.is_none() {
        return value
            .get("fields")
            .cloned()
            .ok_or("Number snapshot truncated; comparison unknown".into());
    }
    if info.kind == DefKind::Resource {
        let id = value
            .get("id")
            .and_then(Json::as_i64)
            .and_then(|id| ids.get(&id));
        let open = value.get("open");
        let (Some(id), Some(open)) = (id, open) else {
            return Err("resource snapshot missing; comparison unknown".into());
        };
        let mut r = Json::object();
        r.set("resource", *id);
        r.set("open", open.clone());
        return Ok(r);
    }
    if info.name == "List" && info.span.is_none() {
        let [elem] = args.as_slice() else {
            return Err("list element type missing; comparison unknown".into());
        };
        let Json::Array(xs) = value else {
            return Err("list evidence truncated; comparison unknown".into());
        };
        return xs
            .into_iter()
            .map(|v| portable_value(v, elem, tables, vars, ids))
            .collect::<Result<Vec<_>, _>>()
            .map(Json::Array);
    }
    let mut inner = vars.clone();
    for (param, arg) in tables.generics.get(def).into_iter().flatten().zip(args) {
        let t = if let Ty::Param(d) = arg {
            vars.get(d).unwrap_or(arg)
        } else {
            arg
        };
        inner.insert(*param, t.clone());
    }
    if info.kind == DefKind::Enum {
        let tag = value
            .get("variant")
            .and_then(Json::as_i64)
            .ok_or("enum evidence missing; comparison unknown")? as usize;
        let variants = tables
            .variants
            .get(def)
            .ok_or("enum layout missing; comparison unknown")?;
        let entry = if info.name == "Option" && info.span.is_none() {
            let name = if tag == 1 { "Some" } else { "None" };
            variants.iter().find(|(d, _)| tables.def(*d).name == name)
        } else {
            variants.get(tag)
        };
        let payload_types = &entry.ok_or("enum layout missing; comparison unknown")?.1;
        let Some(Json::Array(payload)) = value.get("payload") else {
            return Err("enum evidence truncated; comparison unknown".into());
        };
        if payload.len() != payload_types.len() {
            return Err("enum evidence truncated; comparison unknown".into());
        }
        let projected = payload
            .iter()
            .cloned()
            .zip(payload_types)
            .map(|(v, t)| portable_value(v, t, tables, &inner, ids))
            .collect::<Result<Vec<_>, _>>()?;
        let mut value = value;
        value.set("payload", Json::Array(projected));
        return Ok(value);
    }
    let Json::Object(xs) = value else {
        return Err("record evidence truncated; comparison unknown".into());
    };
    xs.into_iter()
        .map(|(name, value)| {
            let ty =
                if name == "inner" && matches!(info.kind, DefKind::Newtype | DefKind::Refinement) {
                    tables.newtype_inners.get(def)
                } else {
                    tables
                        .fields
                        .get(def)
                        .and_then(|fs| fs.iter().find(|(n, _)| *n == name))
                        .map(|(_, t)| t)
                };
            let value = if let Some(ty) = ty {
                portable_value(value, ty, tables, &inner, ids)?
            } else {
                value
            };
            Ok((name, value))
        })
        .collect::<Result<Vec<_>, _>>()
        .map(Json::Object)
}

#[cfg(test)]
mod tests;
