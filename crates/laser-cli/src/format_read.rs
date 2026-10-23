//! Formatting applies only the checker's mechanical redundant-mode proposal.
use crate::{commands::Compilation, output::Output, query_support as q};
use laser_core::{Diagnostic, FileId, diag::Diagnostics};
use laser_syntax::ast::{File, ItemKind, ParamMode};
use std::collections::{BTreeMap, BTreeSet};

// @ref LLP 0001.019#2-read-only-access-a-read-mode-enforced-by-what-the-scope-touched — handle-free read is canonicalized to default mode
pub(crate) fn apply(
    c: &mut Compilation,
    out: &mut Output<'_>,
) -> Result<Option<BTreeMap<FileId, String>>, String> {
    let mut rewritten_sources = BTreeMap::new();
    let candidates = q::items(c)
        .into_iter()
        .filter_map(|(_, item)| {
            let ItemKind::Fn(f) = &item.kind else {
                return None;
            };
            (f.self_param
                .as_ref()
                .is_some_and(|p| p.mode == ParamMode::Read)
                || f.params.iter().any(|p| p.mode == ParamMode::Read))
            .then_some(item.span.file)
        })
        .collect::<BTreeSet<_>>();
    let mut checked_paths = BTreeSet::new();
    let mut diagnostics = Vec::new();
    let mut failed = false;
    for file in candidates {
        let path = &c.inputs.canonical_paths[file.0 as usize];
        if checked_paths.contains(path) {
            continue;
        }
        // A mode edit needs the package's declarations, even when only one
        // file is being formatted. Keep dependency files outside the write set.
        let checked = q::load_file_package(&path.to_string_lossy())?;
        checked_paths.extend(checked.inputs.canonical_paths.iter().cloned());
        if checked.errors() != 0 {
            checked.diagnostics(out);
            failed = true;
        }
        let files = checked
            .inputs
            .canonical_paths
            .iter()
            .enumerate()
            .filter_map(|(from, path)| {
                c.inputs
                    .canonical_paths
                    .iter()
                    .position(|p| p == path)
                    .map(|to| (FileId(from as u32), FileId(to as u32)))
            })
            .collect::<BTreeMap<_, _>>();
        for proposal in &checked.check_diags.items {
            if proposal.code != "W_READ_REDUNDANT" {
                continue;
            }
            let Some(&file) = files.get(&proposal.span.file) else {
                continue;
            };
            let mut proposal = proposal.clone();
            proposal.span.file = file;
            if let Some(rewrite) = &mut proposal.rewrite {
                for edit in &mut rewrite.edits {
                    edit.span.file = files[&edit.span.file];
                }
            }
            diagnostics.push(proposal);
        }
    }
    if failed {
        return Ok(None);
    }
    for file in &mut c.files {
        let source = c.inputs.sources.get(file.file);
        if let Some((rewritten, text)) = rewrite(file.file, &source.text, &diagnostics) {
            // The source-aware printer must use the text that these new spans index.
            rewritten_sources.insert(file.file, text);
            *file = rewritten;
        }
    }
    Ok(Some(rewritten_sources))
}
fn rewrite(file: FileId, source: &str, diagnostics: &[Diagnostic]) -> Option<(File, String)> {
    let mut edits = diagnostics
        .iter()
        .filter(|d| d.code == "W_READ_REDUNDANT")
        .filter_map(|d| d.rewrite.as_ref())
        .filter(|r| !r.edits.is_empty() && r.edits.iter().all(|e| e.span.file == file))
        .flat_map(|r| r.edits.iter())
        .collect::<Vec<_>>();
    if edits.is_empty() {
        return None;
    }
    edits.sort_by_key(|e| (e.span.start, e.span.end, &e.text));
    edits.dedup();
    if edits.windows(2).any(|w| w[0].span.end > w[1].span.start) {
        return None;
    }
    let mut text = source.to_string();
    for edit in edits.into_iter().rev() {
        let a = edit.span.start as usize;
        let b = edit.span.end as usize;
        if a > b || b > text.len() || !text.is_char_boundary(a) || !text.is_char_boundary(b) {
            return None;
        }
        // A mode's proposal spans through the parameter name. Attributes and
        // comment trivia in that prefix must survive the mechanical deletion.
        let mut range = a..b;
        if edit.text.is_empty() {
            use laser_syntax::token::TokenKind;
            let tokens = laser_syntax::lex(file, &source[a..b], &mut Diagnostics::new());
            if let Some(token) = tokens
                .iter()
                .rev()
                .find(|t| !matches!(t.kind, TokenKind::Eof | TokenKind::Newline))
            {
                if matches!(&token.kind, TokenKind::Ident(word) if word == "read") {
                    range = a + token.span.start as usize..a + token.span.end as usize;
                }
            }
        }
        text.replace_range(range, &edit.text);
    }
    let mut diagnostics = Diagnostics::new();
    let (parsed, _) = laser_syntax::parse_file(file, &text, 0, &mut diagnostics);
    (!diagnostics.has_errors()).then_some((parsed, text))
}

#[cfg(test)]
mod tests {
    use super::*;
    use laser_core::{
        Span,
        diag::{Rewrite, RewriteEdit},
    };
    fn proposal(file: FileId, a: usize, b: usize, text: &str) -> Diagnostic {
        let span = Span::new(file, a as u32, b as u32);
        Diagnostic::warning("W_READ_REDUNDANT", span, "handle-free value").with_rewrite(Rewrite {
            edits: vec![RewriteEdit {
                span,
                text: text.into(),
            }],
            explains: "use default mode".into(),
        })
    }
    #[test]
    fn only_redundant_read_proposals_are_applied_and_multiple_edits_keep_offsets() {
        let source = "#[id(\"kept\")]\nfn f(read x: i53, read y: i53) -> i53 { x + y }";
        let a = source.find("read x").unwrap();
        let b = source.find("read y").unwrap();
        let diagnostics = vec![
            proposal(FileId(0), a, a + 5, ""),
            proposal(FileId(0), b, b + 5, ""),
        ];
        let (parsed, _) = rewrite(FileId(0), source, &diagnostics).unwrap();
        let printed = laser_syntax::print_file(&parsed);
        assert!(!printed.contains("read "));
        assert!(printed.contains("fn f(x: i53, y: i53)"));
        assert!(printed.contains("kept"));
        assert!(rewrite(FileId(1), source, &diagnostics).is_none());
        let mut unrelated = diagnostics.clone();
        for d in &mut unrelated {
            d.code = "E_READ_WRITE";
        }
        assert!(rewrite(FileId(0), source, &unrelated).is_none());
    }
    #[test]
    fn redundant_read_rewrites_preserve_binary_continuations() {
        let source = "fn f(read x: i53) -> i53 {\n  x + 12345 +\n    1\n}\n";
        let a = source.find("read x").unwrap();
        let diagnostics = [proposal(FileId(0), a, a + 5, "")];
        let (parsed, rewritten) = rewrite(FileId(0), source, &diagnostics).unwrap();
        let printed = laser_syntax::print_file_with_source(&parsed, &rewritten);
        assert!(printed.contains("12345 +\n"), "{printed}");
        assert!(!printed.contains("read "), "{printed}");
    }
    #[test]
    fn redundant_read_rewrites_preserve_prefix_attributes_and_comments() {
        let source = "fn f(#[noescape] read // mode explanation\n x: i53) -> i53 { x }\n";
        let a = source.find("#[noescape]").unwrap();
        let b = source.find("x: i53").unwrap();
        let diagnostics = [proposal(FileId(0), a, b, "")];
        let (parsed, rewritten) = rewrite(FileId(0), source, &diagnostics).unwrap();
        let first = laser_syntax::print_file_with_source(&parsed, &rewritten);
        assert!(first.contains("#[noescape]"), "{first}");
        assert_eq!(first.matches("// mode explanation").count(), 1, "{first}");
        assert!(!first.contains("read "), "{first}");
        let (again, _) = laser_syntax::parse_file(FileId(0), &first, 0, &mut Diagnostics::new());
        assert_eq!(laser_syntax::print_file_with_source(&again, &first), first);
    }
    #[test]
    fn conflicting_invalid_or_unparseable_proposals_leave_source_untouched() {
        let source = "fn f(read x: i53) {}";
        let a = source.find("read").unwrap();
        for diagnostics in [
            vec![
                proposal(FileId(0), a, a + 5, ""),
                proposal(FileId(0), a + 1, a + 5, ""),
            ],
            vec![proposal(FileId(0), 0, source.len() + 1, "")],
            vec![proposal(FileId(0), a, a + 5, "{")],
        ] {
            assert!(rewrite(FileId(0), source, &diagnostics).is_none());
        }
    }
}
