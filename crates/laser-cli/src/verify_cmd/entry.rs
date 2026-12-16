//! @ref LLP 0038.007#entry-diagnostics — retain each entry diagnostic,
//! including repeated messages at the same source row. Leave the proof
//! and dependency channels independent of source diagnostics.
use crate::{format_span_loc, jstr};
use laser_ir::{Diagnostic, IrModule};
use laser_syntax::compact::SourceMap;

pub(super) fn json(path: &str, m: &IrModule, map: Option<&SourceMap>) -> String {
    let items = m
        .diagnostics
        .iter()
        .map(|d| item(path, &m.source, map, d))
        .collect::<Vec<_>>();
    format!(r#","entry_diagnostics":[{}]"#, items.join(","))
}

fn item(path: &str, beam: &str, map: Option<&SourceMap>, d: &Diagnostic) -> String {
    // A span can cross statement boundaries. Only the first occupied
    // byte selects a row. Keep the raw span for synthetic gaps and EOF.
    let row = map.and_then(|map| {
        let origin = map.row_at(d.span.start)?;
        (d.span.start < d.span.end).then_some((&map.source, origin))
    });
    let (source, kind, text, span) = match row {
        Some((src, origin)) => ("k", "row", src.as_str(), origin.span),
        None => ("generated-beam", "diagnostic", beam, d.span),
    };
    format!(
        r#"{{"file":{},"code":{},"severity":"{:?}","message":{},"hint":{},"source":"{source}","span_kind":"{kind}","span":[{},{}],"loc":{}}}"#,
        jstr(path),
        jstr(d.code),
        d.severity,
        jstr(&d.message),
        d.hint.as_deref().map(jstr).unwrap_or_else(|| "null".into()),
        span.start,
        span.end,
        jstr(&format_span_loc(Some(text), span)),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use laser_syntax::{Span, compact::lower_mapped};

    #[test]
    fn gaps_and_empty_spans_have_no_invented_k_parent() {
        let src = "fn pick(a: u32) -> u32:\n  if a==0:\n    return 1\n  return 0\n";
        let (beam, _, map) = lower_mapped(src).unwrap();
        let offset = beam.find("return 1").unwrap() as u32;
        let gap = beam[offset as usize..].find('}').unwrap() as u32 + offset;
        let render = |span| {
            item(
                "dir/\"quoted\".lsrk",
                &beam,
                Some(&map),
                &Diagnostic {
                    code: "LSR0000",
                    severity: laser_ir::Severity::Warning,
                    message: "line\n\t\"quoted\"".to_owned(),
                    span,
                    hint: None,
                },
            )
        };
        let row = render(Span::new(offset, gap + 1));
        assert!(row.contains(r#""source":"k","span_kind":"row""#), "{row}");
        assert!(row.contains(r#""message":"line\n\t\"quoted\"","hint":null"#));
        assert!(row.contains(r#""file":"dir/\"quoted\".lsrk""#));
        assert!(map.origin(Span::new(gap, gap + 1)).is_some());
        for span in [
            Span::new(gap, gap + 1),
            Span::new(offset, offset),
            Span::new(beam.len() as u32, beam.len() as u32),
        ] {
            let text = render(span);
            assert!(
                text.contains(r#""source":"generated-beam","span_kind":"diagnostic""#),
                "{text}"
            );
            assert!(text.contains(&format!("\"span\":[{},{}]", span.start, span.end)));
        }
    }
}
