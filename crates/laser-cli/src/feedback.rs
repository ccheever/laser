//! @ref LLP 0037.001#revised-trial — present a validated verdict. No
//! decision about whether to accept a program belongs in this module.
use crate::jstr;
use laser_ir::{IrModule, IrStmt};
use laser_syntax::compact::SourceMap;
use laser_verify::contracts::CertificationFailure as Failure;

pub(crate) struct Feedback {
    pub json: String,
    pub messages: Vec<String>,
}

pub(crate) fn explain(m: &IrModule, map: Option<&SourceMap>, failures: &[Failure]) -> Feedback {
    let mut details = Vec::new();
    let mut messages = Vec::new();
    let mut claims = Vec::new();
    for failure in failures {
        let (kind, id, claim) = match failure {
            Failure::Cutpoint(id) => ("cutpoint", Some(*id), None),
            Failure::Claim { id, claim, .. } => ("claim", Some(*id), Some(*claim)),
            Failure::Incomplete => ("incomplete", None, None),
        };
        let function = id.and_then(|id| m.functions.iter().find(|f| f.id.0 == id));
        let line = function
            .and_then(|f| map?.statement_at(f.header_span.start))
            .map(|o| o.line);
        let blocked = matches!(claim, Some("bounds_eliminated" | "no_trap"))
            && failures
                .iter()
                .any(|e| matches!(e, Failure::Cutpoint(i) if Some(*i) == id));
        let name = function.map(|f| f.name.as_str());
        // K owner expansion encodes the method in the IR name. Give
        // readers the same spelling as query while retaining the raw id.
        let display = name.map(crate::effects::display);
        let null = || "null".to_string();
        details.push(format!(
            r#"{{"module":{},"fn":{},"fn_id":{},"kind":"{kind}","claim":{},"k_declaration_line":{},"blocked_by_cutpoint":{blocked},"display_name":{}}}"#,
            jstr(&m.name), name.map_or_else(null, jstr), id.map_or_else(null, |i| i.to_string()),
            claim.map_or_else(null, jstr), line.map_or_else(null, |l| l.to_string()),
            display.as_deref().map_or_else(null, jstr)
        ));
        let mut at = m.name.clone();
        if let Some(name) = display {
            at.push_str(&format!(".{name}"));
        }
        if let Some(id) = id {
            at.push_str(&format!(" (function {id})"));
        }
        if let Some(line) = line {
            at.push_str(&format!(", declared on K line {line}"));
        } else if let Some((offset, path)) = map.and_then(|m| m.beam_fragment.as_ref())
            && let Some(pos) = function.and_then(|f| f.header_span.start.checked_sub(*offset))
        {
            let (line, _) = crate::byte_offset_to_line_col(&m.source[*offset as usize..], pos);
            at.push_str(&format!(", declared at {path}:{line}"));
        }
        match failure {
            Failure::Cutpoint(_) => {
                let mut msg = format!("{at}: Lean cutpoint check failed. Function not proved.");
                if let Some(f) = function {
                    cutpoint_context(&mut msg, m, map, f, failures);
                }
                messages.push(msg);
            }
            Failure::Incomplete => messages.push(format!("{at}: incomplete Lean verdict")),
            Failure::Claim { claim, .. } => {
                let note = if blocked {
                    " (blocked by this function's failed cutpoint check)"
                } else if matches!(*claim, "no_alloc" | "no_trap") {
                    " (includes callees)"
                } else {
                    ""
                };
                claims.push(format!("{at}: failed certify {claim}{note}"));
            }
        }
    }
    messages.extend(claims);
    Feedback {
        json: format!(r#","certification_details":[{}]"#, details.join(",")),
        messages,
    }
}

// @ref LLP 0041#counted-loop-expressions — the checker reports one
// verdict per function. A rejected callee can prevent checking its
// caller. Do not claim the caller is otherwise valid, or guess which
// of several loops was responsible.
fn cutpoint_context(
    msg: &mut String,
    m: &IrModule,
    map: Option<&SourceMap>,
    f: &laser_ir::IrFunction,
    failures: &[Failure],
) {
    fn loops(body: &[IrStmt], map: &SourceMap, lines: &mut Vec<usize>) {
        for stmt in body {
            match stmt {
                IrStmt::ForCounted { span, body, .. } | IrStmt::While { span, body, .. } => {
                    if let Some(origin) = map.statement_at(span.start) {
                        lines.push(origin.line);
                    }
                    loops(body, map, lines);
                }
                IrStmt::If {
                    then_body,
                    else_body,
                    ..
                } => {
                    loops(then_body, map, lines);
                    loops(else_body, map, lines);
                }
                IrStmt::WithLock { body, .. } => loops(body, map, lines),
                IrStmt::Match { arms, .. } => {
                    for arm in arms {
                        loops(&arm.body, map, lines);
                    }
                }
                IrStmt::SwitchInt { arms, default, .. } => {
                    for arm in arms {
                        loops(&arm.body, map, lines);
                    }
                    loops(default, map, lines);
                }
                _ => {}
            }
        }
    }
    let calls = laser_verify::contracts::scan_fn_effects_exhaustive(f, m).local_calls;
    for callee in calls {
        if callee == f.id {
            msg.push_str(" Lean cannot check this recursive call.");
        } else if failures.contains(&Failure::Cutpoint(callee.0)) {
            if let Some(g) = m.functions.iter().find(|g| g.id == callee) {
                let name = crate::effects::display(&g.name);
                msg.push_str(&format!(" Calls {name}, whose cutpoint check also failed."));
            }
        }
    }
    if let Some(map) = map {
        let mut lines = Vec::new();
        loops(&f.body, map, &mut lines);
        match lines.as_slice() {
            [] => {}
            [line] => msg.push_str(&format!(" See the loop on K line {line}.")),
            _ => {
                let list = lines
                    .iter()
                    .map(usize::to_string)
                    .collect::<Vec<_>>()
                    .join(", ");
                msg.push_str(&format!(" See loops on K lines {list}."));
            }
        }
    }
}

// @ref LLP 0037.002#a-read-through-the-output-parameter — profile errors
// have statement locations, independently of portable proof results.
pub(crate) fn output_error(
    module: &str,
    map: Option<&SourceMap>,
    error: laser_emit_c::OutputError,
) -> String {
    match error.span.and_then(|span| map?.statement_at(span.start)) {
        Some(origin) => format!(
            "{module}, K line {}: --prefix-output profile restriction: {}",
            origin.line, error.reason
        ),
        None => error.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use laser_syntax::{Span, compact::lower_mapped};

    #[test]
    fn report_only_actual_statement_origins() {
        let (beam, _, map) =
            lower_mapped("fn f(edit s: Slice[u32]) -> u32:\n  s[0]+=1\n  return 0\n").unwrap();
        let offset = |s| beam.find(s).unwrap() as u32;
        for start in [offset("let "), offset("s.set")] {
            assert_eq!(map.statement_at(start).unwrap().line, 2);
        }
        for start in [offset("{"), offset("}"), beam.len() as u32, u32::MAX] {
            assert!(map.statement_at(start).is_none());
            let err = laser_emit_c::OutputError {
                span: Some(Span::new(start, start)),
                reason: "unsupported".into(),
            };
            assert!(output_error("f", Some(&map), err).contains("lowered bytes"));
        }
        let m = laser_ir::elaborate_source("quoted\"name", &beam);
        let report = explain(
            &m,
            Some(&map),
            &[Failure::Cutpoint(99), Failure::Incomplete],
        );
        assert!(report.json.contains(r#""module":"quoted\"name","fn":null"#));
        assert!(!report.messages.join("").contains("K line"));
        let report = explain(&m, None, &[Failure::Cutpoint(0)]);
        assert!(report.messages[0].contains(".f (function 0)"));
        assert!(report.json.contains(r#""k_declaration_line":null"#));
    }
}
