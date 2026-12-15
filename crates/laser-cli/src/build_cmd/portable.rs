//! @ref LLP 0039.001#trial — the standalone replay returns a site mask.
//! It discards the mapping needed for a verdict on any source postcondition.
use crate::jstr;
use laser_ir::IrModule;
use laser_syntax::{TokenKind, compact::SourceMap, lex};
use laser_verify::LeanCheckMask;

pub(super) fn sites(mask: Option<&LeanCheckMask>) -> String {
    match mask {
        Some(m) if m.total_sites == 0 => "Lean CheckIr (no sites)".into(),
        Some(m) => format!(
            "{}/{} CheckIr sites approved by Lean",
            m.approved_sites, m.total_sites
        ),
        None => "tier1-octagon (UNVERIFIED --tier1-only)".into(),
    }
}

// Use the exact input to lowering, even on a warm object hit. Generated
// helpers have no reliable spelling. A nearby source line is not evidence.
fn declaration(map: &SourceMap, start: u32) -> Option<&str> {
    let span = map.statement_at(start)?.span;
    let line = map.source.get(span.start as usize..span.end as usize)?;
    let mut tokens = lex(line).into_iter();
    if tokens.next()?.text(line) != "ensures" {
        return None;
    }
    let end = tokens
        .find(|t| t.kind == TokenKind::Comment)
        .map_or(line.len(), |t| t.span.start as usize);
    Some(line[..end].trim_end())
}

const SCOPE: &str = "Portable K under entry assumptions. Entry guards are separate. \
    Trust includes K lowering, CheckIr serialization, compiler effects under declared imports, \
    ABI loans, native emission, toolchain and host. No proof of termination or native behavior.";

pub(super) fn report(
    module: &IrModule,
    map: &SourceMap,
    mask: Option<&LeanCheckMask>,
    writes: Option<bool>,
    json: bool,
) -> String {
    let (key, scope) = if let Some(w) = module.pointer_width {
        ("target_k", SCOPE.replace("Portable K", &format!("{}-bit K", w.bits())))
    } else {
        ("portable_k", SCOPE.to_owned())
    };
    let outputs = match writes {
        Some(true) => "completed",
        Some(false) => "incomplete",
        None => "none requested",
    };
    let certification = if module.functions.iter().all(|f| f.certify.is_empty()) {
        "none requested"
    } else if mask.is_some() {
        "compiler checks passed"
    } else {
        "unverified"
    };
    let mut rows = Vec::new();
    for f in &module.functions {
        let mut cert = Vec::new();
        if f.certify.no_alloc {
            cert.push("no_alloc");
        }
        if f.certify.no_trap {
            cert.push("no_trap");
        }
        if f.certify.bounds_eliminated {
            cert.push("bounds_eliminated");
        }
        let mut posts = Vec::new();
        for (i, expr) in f.ensures.iter().enumerate() {
            let clause = i + 1;
            let source = declaration(map, expr.span().start);
            let (status, note) = match source {
                Some(_) if mask.is_some() => ("NotEvaluated", "not evaluated by this build"),
                Some(_) => ("NotEvaluated", "Lean disabled"),
                None => ("Unknown", "unknown source"),
            };
            posts.push(if json {
                format!(
                    r#"{{"clause":{clause},"source":{},"status":"{status}"}}"#,
                    source.map_or_else(|| "null".into(), jstr)
                )
            } else {
                let text = source.unwrap_or("ensures");
                format!("    #{clause} {text} — {note}")
            });
        }
        if json {
            rows.push(format!(
                r#"{{"fn":{},"export_abi":{},"certify_requests":[{}],"lean_ensures":[{}]}}"#,
                jstr(&f.name),
                f.export_abi,
                cert.iter().map(|s| jstr(s)).collect::<Vec<_>>().join(","),
                posts.join(",")
            ));
        } else {
            let mut row = format!("  {}.{}", module.name, crate::effects::display(&f.name));
            if !cert.is_empty() {
                row.push_str(&format!("  certify {} ({certification})", cert.join(", ")));
            }
            if posts.is_empty() {
                row.push_str("  no ensures requested");
            } else {
                row.push('\n');
                row.push_str(&posts.join("\n"));
            }
            rows.push(row);
        }
    }
    let residual = mask.map(|m| m.total_sites.saturating_sub(m.approved_sites));
    if json {
        format!(
            r#","{key}":{{"output_writes":"{outputs}","sites":{},"residual_sites":{},"certify":"{certification}","functions":[{}],"scope":{}}}"#,
            jstr(&sites(mask)),
            residual.map_or_else(|| "null".into(), |n| n.to_string()),
            rows.join(","),
            jstr(&scope)
        )
    } else {
        let remaining = residual
            .filter(|n| *n != 0)
            .map_or_else(String::new, |n| format!(", {n} residual"));
        format!(
            "  {}{remaining}, output writes {outputs}\n{}\n  {scope}",
            sites(mask),
            rows.join("\n")
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_origin_cannot_borrow_a_nearby_clause() {
        let (beam, _, map) = laser_syntax::compact::lower_mapped(
            "fn id(x: u32) -> u32:\n  ensures result==x\n  return x\n",
        )
        .unwrap();
        assert_eq!(declaration(&map, beam.find("return").unwrap() as u32), None);
        let m = laser_ir::elaborate_source("item", &beam);
        let unmapped = report(&m, &SourceMap::default(), None, None, true);
        assert!(unmapped.contains(r#""source":null,"status":"Unknown""#));
    }
}
