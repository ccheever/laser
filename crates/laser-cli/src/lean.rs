//! Process boundary to the independently executable Lean semantics.
//! @ref LLP 0002#b5-budgets-and-operations — this is an opt-in asynchronous lane
use crate::{
    commands::Compilation,
    lean_emit,
    output::{Output, record},
};
use laser_core::{Diagnostic, Json};
use laser_syntax::ast::{BinOp, Expr, ExprKind, File, Item, ItemKind, StmtKind};
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
};

fn load(path: &str) -> Result<Compilation, String> {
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
            None
        }
    }
}

pub(crate) fn emit(
    path: &str,
    destination: Option<&str>,
    out: &mut Output<'_>,
) -> Result<i32, String> {
    let c = load(path)?;
    let Some(text) = embedding(&c, out) else {
        return Ok(2);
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
fn project() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../semantics")
}
fn lake() -> PathBuf {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .map(|p| p.join(".elan/bin/lake"))
        .filter(|p| p.is_file())
        .unwrap_or_else(|| "lake".into())
}
fn process(command: &mut Command, action: &str) -> Result<String, String> {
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
            let mut r = record("verify", &c.inputs.revision);
            r.set(
                "status",
                if b.is_some_and(|j| j.get("status").and_then(Json::as_str) == Some("unknown")) {
                    "unknown"
                } else {
                    "divergent"
                },
            );
            r.set("index", i);
            r.set("pilot", a.cloned().unwrap_or(Json::Null));
            r.set("lean", b.cloned().unwrap_or(Json::Null));
            r.set("embedding", file.to_string_lossy().as_ref());
            out.emit(r);
            return Ok(1);
        }
    }
    let mut r = record("verify", &c.inputs.revision);
    r.set("status", "equal");
    r.set("count", count);
    out.emit(r);
    let _ = fs::remove_file(file);
    Ok(0)
}

/// Source rendering belongs to the observation adapter, not the semantics.
/// It identifies the evaluated operand snapshots already present in Pilot's trace.
fn expression_text(expr: &Expr) -> String {
    let file = File {
        id: expr.id,
        span: expr.span,
        file: expr.span.file,
        profile: None,
        items: vec![Item {
            id: expr.id,
            span: expr.span,
            docs: vec![],
            attrs: vec![],
            is_pub: false,
            kind: ItemKind::Test(laser_syntax::ast::TestDecl {
                name_span: expr.span,
                name: String::new(),
                body: laser_syntax::ast::Block {
                    id: expr.id,
                    span: expr.span,
                    stmts: vec![laser_syntax::ast::Stmt {
                        id: expr.id,
                        span: expr.span,
                        kind: StmtKind::Expr(expr.clone()),
                    }],
                },
            }),
        }],
    };
    let printed = laser_syntax::print_file(&file);
    printed
        .strip_prefix("test \"\" {\n")
        .unwrap_or(&printed)
        .trim_end()
        .trim_end_matches('}')
        .trim()
        .chars()
        .take(2048)
        .collect()
}
fn portable(c: &Compilation, report: &laser_pilot::TestReport) -> Result<Json, String> {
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
    let mut operands = Vec::new();
    for f in &c.files {
        for item in &f.items {
            crate::query_support::body(item, &mut |_| {}, &mut |s| {
                if let StmtKind::Assert { cond, .. } = &s.kind {
                    if report.span == Some(cond.span) {
                        operands = match &cond.kind {
                            ExprKind::Binary { op, lhs, rhs }
                                if !matches!(op, BinOp::And | BinOp::Or) =>
                            {
                                vec![expression_text(lhs), expression_text(rhs)]
                            }
                            _ => vec![expression_text(cond)],
                        };
                    }
                }
            });
        }
    }
    let captures = trap
        .get("subexpressions")
        .and_then(Json::as_array)
        .ok_or("Pilot failed assertion has no values")?;
    let mut before = captures.len();
    // Completion order: right operand last, then the left operand before it.
    let mut values = Vec::new();
    for operand in operands.iter().rev() {
        let at = captures[..before].iter().rposition(|j| j.get("text").and_then(Json::as_str) == Some(operand))
            .ok_or_else(|| format!("Pilot assertion evidence omits operand `{operand}` (capture bound); comparison unknown"))?;
        values.push(
            captures[at]
                .get("value")
                .cloned()
                .ok_or("operand lacks value")?,
        );
        before = at;
    }
    if operands.is_empty() {
        return Err("cannot locate Pilot assertion".into());
    }
    values.reverse();
    r.set("values", Json::Array(values));
    Ok(r)
}

#[cfg(test)]
mod tests;
