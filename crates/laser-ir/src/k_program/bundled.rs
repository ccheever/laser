//! @ref LLP 0043.009#revision-after-review — select one declaration by
//! syntax. No filesystem module, synthetic builtin or imported proof.
use super::{Diagnostic, IrModule, Item, ProgramIr, Severity, Source, Ty, compact};
use crate::{CertifySet, FacetSet, ScalarTy};
use laser_syntax::ParamMode;

pub(super) const TEXT: &str = include_str!("../../../../std/fmt_bytes.lsr");
const FOLD: &str = "to_lower_ascii";

pub(super) fn source(text: &str) -> Result<Source, String> {
    let parsed = laser_syntax::parse(text);
    if let Some(error) = parsed.errors.first() {
        let line = text.as_bytes()[..error.span.start as usize]
            .iter()
            .filter(|&&b| b == b'\n')
            .count()
            + 1;
        return Err(format!("std/fmt_bytes.lsr:{line}: {}", error.message));
    }
    let mut found = None;
    for item in parsed.ast.items {
        if let Item::Fn(f) = item
            && f.name == FOLD
        {
            if !f.is_pub
                || !f.attrs.is_empty()
                || !f.generic_params.is_empty()
                || found.replace(f.span).is_some()
            {
                return Err(format!(
                    "std/fmt_bytes.lsr: expected one plain public {FOLD}"
                ));
            }
        }
    }
    let span = found.ok_or_else(|| format!("std/fmt_bytes.lsr: missing {FOLD}"))?;
    let start = span.start as usize;
    let mut beam: String = text.as_bytes()[..start]
        .iter()
        .map(|&b| {
            if b == b'\n' || b == b'\r' {
                b as char
            } else {
                ' '
            }
        })
        .collect();
    beam.push_str(&text[start..span.end as usize]);
    Ok(Source {
        variants: vec![],
        beam,
        map: compact::SourceMap::verbatim(text),
        imports: vec![],
        types: vec![],
    })
}

fn expected(m: &IrModule) -> bool {
    let [f] = m.functions.as_slice() else {
        return false;
    };
    let [id] = f.params.as_slice() else {
        return false;
    };
    let param = &f.locals[id.0 as usize];
    let byte = Ty::Scalar(ScalarTy::U8);
    m.closed_calls
        && f.name == FOLD
        && f.is_pub
        && f.export_abi
        && (param.name.as_str(), param.ty, param.mode, param.is_project)
            == ("b", byte, ParamMode::In, false)
        && f.ret_ty == byte
        && f.requires.is_empty()
        && f.ensures.is_empty()
        && f.facets
            == FacetSet {
                no_gc: true,
                ..Default::default()
            }
        && f.certify
            == CertifySet {
                no_alloc: true,
                bounds_eliminated: true,
                no_trap: true,
            }
}

pub(super) fn check(p: &mut ProgramIr) {
    if !p.k_sources.contains_key(compact::BUNDLED_FMT) {
        return;
    }
    for m in &mut p.modules {
        let err = |span, message| Diagnostic {
            code: "LSR0203",
            severity: Severity::Error,
            span,
            message,
            hint: None,
        };
        if m.name == compact::BUNDLED_FMT {
            if !expected(m) && !m.has_errors() {
                let span = m
                    .functions
                    .first()
                    .map_or(laser_syntax::Span::new(0, 0), |f| f.header_span);
                m.diagnostics.push(err(
                    span,
                    format!("bundled {FOLD} requires its checked byte signature and certificates"),
                ));
            }
            continue;
        }
        if !m
            .imported_fns
            .iter()
            .any(|i| i.module == compact::BUNDLED_FMT)
        {
            continue;
        }
        // check_names already handles function declarations and duplicate
        // native symbols. K groups local values and types separately.
        let conflict = m
            .functions
            .iter()
            .flat_map(|f| &f.locals)
            .filter(|l| !l.is_temp && l.name == FOLD)
            .map(|l| l.span)
            .chain(m.consts.iter().filter(|c| c.name == FOLD).map(|c| c.span))
            .chain(m.records.iter().filter(|r| r.name == FOLD).map(|r| r.span))
            .chain(m.sums.iter().filter(|s| s.name == FOLD).map(|s| s.span))
            .next();
        if let Some(span) = conflict {
            m.diagnostics.push(err(
                span,
                format!("declaration shadows bundled function {FOLD}"),
            ));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spans_follow_the_original_declaration_and_edits_are_rechecked() {
        let build = |text: &str| {
            let src = source(text).unwrap();
            let m = crate::elaborate_k(compact::BUNDLED_FMT, &src.beam, &[], None).0;
            let line = src.map.origin(m.functions[0].header_span).unwrap().line;
            assert!(
                text.lines()
                    .nth(line - 1)
                    .unwrap()
                    .starts_with("pub fn to_lower_ascii")
            );
            (m, line)
        };
        let (original, line) = build(TEXT);
        assert!(expected(&original) && !original.has_errors());
        let (moved, moved_line) = build(&format!("// café\r\n{TEXT}"));
        assert!(expected(&moved) && !moved.has_errors());
        assert_eq!(moved_line, line + 1);
        for (from, to) in [("in b: u8", "in b: u32"), (", no_trap", "")] {
            let (changed, _) = build(&TEXT.replace(from, to));
            assert!(!expected(&changed));
        }
        let (missing, _) = build(&TEXT.replacen("return b\n", "return helper(b)\n", 1));
        assert!(missing.has_errors());
        assert!(source(&format!("{TEXT}\n{TEXT}")).is_err());
        assert!(source(&TEXT.replace("pub fn to_lower_ascii", "fn to_lower_ascii")).is_err());
        assert!(source(&format!("{TEXT}\npub fn")).is_err());
    }
}
