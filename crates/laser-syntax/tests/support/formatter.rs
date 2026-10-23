//! Shared mechanical invariant for printer cases and the live fixture corpus.

use super::syntax::{
    assign_forms,
    ast::{AttrArg, File, ImplItem, Item, ItemKind, TraitItem},
    lex, parse_file, print_file, print_file_with_source,
    token::{TemplateRaw, TokenKind},
};
use laser_core::{FileId, diag::Diagnostics};
use std::collections::BTreeSet;
use std::ops::Range;

fn comment_ranges(source: &str, start: usize, end: usize, out: &mut Vec<Range<usize>>) {
    fn trivia(source: &str, start: usize, end: usize, out: &mut Vec<Range<usize>>) {
        let mut offset = start;
        for line in source[start..end].split_inclusive('\n') {
            let text = line.trim_start();
            if text.starts_with("//") {
                let first = offset + line.len() - text.len();
                out.push(first..first + text.trim_end().len());
            }
            offset += line.len();
        }
    }
    let mut cursor = start;
    for token in lex(FileId(0), &source[start..end], &mut Diagnostics::new()) {
        let first = start + token.span.start as usize;
        let last = start + token.span.end as usize;
        trivia(source, cursor, first, out);
        match token.kind {
            TokenKind::Newline => trivia(source, first, last, out),
            TokenKind::DocComment(_) => out.push(first..last),
            TokenKind::Template(parts) => {
                for part in parts {
                    if let TemplateRaw::Hole(span) = part {
                        comment_ranges(
                            source,
                            start + span.start as usize,
                            start + span.end as usize,
                            out,
                        );
                    }
                }
            }
            _ => {}
        }
        cursor = last;
    }
}

fn inventory_and_code(source: &str) -> (Vec<String>, String) {
    let mut ranges = Vec::new();
    comment_ranges(source, 0, source.len(), &mut ranges);
    let mut texts = Vec::new();
    let mut code = source.as_bytes().to_vec();
    for range in ranges {
        let text = &source[range.clone()];
        texts.push(if let Some(doc) = text.strip_prefix("///") {
            // Doc comments keep the lexer's existing whitespace normalization.
            format!("///{}", doc.trim())
        } else {
            text.trim_end().to_string()
        });
        code[range].fill(b' ');
    }
    texts.sort();
    (texts, String::from_utf8(code).unwrap())
}

fn parse(source: &str) -> File {
    let mut diagnostics = Diagnostics::new();
    let (file, _) = parse_file(FileId(0), source, 0, &mut diagnostics);
    assert!(
        !diagnostics.has_errors(),
        "{source}\n{:?}",
        diagnostics.items
    );
    file
}

fn items(file: &mut File, visit: &mut impl FnMut(&mut Item)) {
    fn walk_item(item: &mut Item, visit: &mut impl FnMut(&mut Item)) {
        visit(item);
        match &mut item.kind {
            ItemKind::Impl(i) => {
                for member in &mut i.items {
                    if let ImplItem::Fn(i) | ImplItem::Type(i) = member {
                        walk_item(i, visit);
                    }
                }
            }
            ItemKind::Trait(t) => {
                for member in &mut t.items {
                    if let TraitItem::Fn(i) | TraitItem::Type(i) = member {
                        walk_item(i, visit);
                    }
                }
            }
            ItemKind::Resource(r) => {
                for member in &mut r.signatures {
                    walk_item(member, visit);
                }
            }
            _ => {}
        }
    }
    for value in &mut file.items {
        walk_item(value, visit);
    }
}

/// Compare comment multiplicity, idempotence, and canonical parses without
/// comments. Canonical printing is also the corpus roundtrip's AST comparison.
/// Ignore only generated identities; authored ids and all other attributes bind.
pub fn assert_preserved(source: &str, formatted: &str) {
    let (before_comments, before_code) = inventory_and_code(source);
    let (after_comments, after_code) = inventory_and_code(formatted);
    assert_eq!(
        after_comments, before_comments,
        "comments changed\n{source}\n{formatted}"
    );
    let again = parse(formatted);
    assert_eq!(
        print_file_with_source(&again, formatted),
        formatted,
        "unstable\n{source}"
    );

    let mut before = parse(&before_code);
    let mut after = parse(&after_code);
    let mut authored_ids = BTreeSet::new();
    items(&mut before, &mut |item| {
        if let Some(attr) = item.attr("id") {
            if let Some(AttrArg::Str(_, id)) = attr.args.first() {
                authored_ids.insert(id.clone());
            }
        }
    });
    items(&mut after, &mut |item| {
        item.attrs.retain(|attr| {
            attr.name.name != "id"
                || matches!(
                    attr.args.first(), Some(AttrArg::Str(_, id)) if authored_ids.contains(id)
                )
        });
    });
    // The CLI materializes inferred record forms as well as generated ids.
    assign_forms(&mut before);
    assign_forms(&mut after);
    assert_eq!(
        print_file(&after),
        print_file(&before),
        "program changed\n{source}\n{formatted}"
    );
}
