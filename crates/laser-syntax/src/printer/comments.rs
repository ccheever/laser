//! Position-keyed source trivia, reattached after canonical syntax is printed.

use crate::lexer::lex_range;
use crate::token::{Punct, TemplateRaw, TokenKind};
use laser_core::{FileId, Span, diag::Diagnostics};
use std::collections::BTreeMap;
use std::ops::Range;

#[derive(PartialEq)]
enum Key {
    Token(TokenKind),
    TemplateStart,
    TemplateEnd,
}
struct Token {
    key: Key,
    span: Span,
}
struct Comment<'a> {
    start: usize,
    text: &'a str,
}

pub(super) enum Boundary {
    Item(Span),
    Statement(Span),
}
impl Boundary {
    fn span(&self) -> Span {
        match self {
            Self::Item(span) | Self::Statement(span) => *span,
        }
    }
}

pub(super) struct ItemOutput {
    pub source: Span,
    pub printed: Range<usize>,
}

fn alignment_chunks(
    source: &[Token],
    printed: &[Token],
    items: &[ItemOutput],
) -> Vec<(Range<usize>, Range<usize>)> {
    // Parent spans overlap their members. Split at every endpoint so each
    // header, member, and closing brace has an independent Myers trace.
    let mut endpoints = Vec::new();
    for item in items {
        endpoints.push((item.printed.start, item.source.start));
        endpoints.push((item.printed.end, item.source.end));
    }
    endpoints.sort_unstable();
    let mut chunks = Vec::new();
    let (mut a, mut b) = (0, 0);
    for (output, input) in endpoints {
        // The parser includes the module profile in the first item's span.
        let end = source.partition_point(|t| t.span.start < input).max(a);
        let output_end = printed.partition_point(|t| (t.span.start as usize) < output);
        if a < end || b < output_end {
            chunks.push((a..end, b..output_end));
        }
        (a, b) = (end, output_end);
    }
    if a < source.len() || b < printed.len() {
        chunks.push((a..source.len(), b..printed.len()));
    }
    chunks
}

fn trivia<'a>(source: &'a str, start: usize, end: usize, comments: &mut Vec<Comment<'a>>) {
    let mut offset = start;
    for line in source[start..end].split_inclusive('\n') {
        let text = line.trim_start();
        if text.starts_with("//") && !text.starts_with("///") {
            comments.push(Comment {
                start: offset + line.len() - text.len(),
                text: text.trim_end(),
            });
        }
        offset += line.len();
    }
}

fn tokens<'a>(
    file: FileId,
    source: &'a str,
    start: usize,
    end: usize,
    comments: &mut Vec<Comment<'a>>,
    out: &mut Vec<Token>,
) {
    let mut cursor = start;
    for token in lex_range(file, source, start, end, &mut Diagnostics::new()) {
        trivia(source, cursor, token.span.start as usize, comments);
        cursor = token.span.end as usize;
        match token.kind {
            TokenKind::Newline => {
                // Collapsed newline spans can also cover whole comment lines.
                trivia(source, token.span.start as usize, cursor, comments);
            }
            TokenKind::Eof => {}
            TokenKind::Template(parts) => {
                out.push(Token {
                    key: Key::TemplateStart,
                    span: Span::new(file, token.span.start, token.span.start + 1),
                });
                for part in parts {
                    if let TemplateRaw::Hole(span) = part {
                        tokens(
                            file,
                            source,
                            span.start as usize,
                            span.end as usize,
                            comments,
                            out,
                        );
                    }
                }
                out.push(Token {
                    key: Key::TemplateEnd,
                    span: Span::new(file, token.span.end - 1, token.span.end),
                });
            }
            kind => out.push(Token {
                key: Key::Token(kind),
                span: token.span,
            }),
        }
    }
}

// Myers alignment accounts for generated ids/forms, reordered attributes, and
// canonical parentheses/commas without relying on the spelling of literals.
fn align(source: &[Token], printed: &[Token]) -> Vec<Option<usize>> {
    let limit = source.len() + printed.len();
    let offset = limit as isize + 1;
    let mut frontier = vec![0; 2 * limit + 3];
    let mut trace: Vec<Vec<isize>> = Vec::new();
    for distance in 0..=limit as isize {
        let mut step = Vec::new();
        for diagonal in (-distance..=distance).step_by(2) {
            let index = (offset + diagonal) as usize;
            let mut x = if diagonal == -distance
                || (diagonal != distance && frontier[index - 1] < frontier[index + 1])
            {
                frontier[index + 1]
            } else {
                frontier[index - 1] + 1
            };
            let mut y = x - diagonal;
            while x < source.len() as isize
                && y < printed.len() as isize
                && source[x as usize].key == printed[y as usize].key
            {
                x += 1;
                y += 1;
            }
            frontier[index] = x;
            step.push(x);
            if x == source.len() as isize && y == printed.len() as isize {
                let mut mapping = vec![None; source.len()];
                for d in (1..=distance).rev() {
                    let previous = &trace[(d - 1) as usize];
                    let at = |k: isize| previous[((k + d - 1) / 2) as usize];
                    let k = x - y;
                    let previous_k = if k == -d || (k != d && at(k - 1) < at(k + 1)) {
                        k + 1
                    } else {
                        k - 1
                    };
                    let previous_x = at(previous_k);
                    let previous_y = previous_x - previous_k;
                    while x > previous_x && y > previous_y {
                        x -= 1;
                        y -= 1;
                        mapping[x as usize] = Some(y as usize);
                    }
                    x = previous_x;
                    y = previous_y;
                }
                while x > 0 && y > 0 {
                    x -= 1;
                    y -= 1;
                    mapping[x as usize] = Some(y as usize);
                }
                return mapping;
            }
        }
        trace.push(step);
    }
    unreachable!("deleting and inserting every token always aligns")
}

struct AttributeAnchor {
    before: Option<usize>,
    after: Option<usize>,
    closed: bool,
}

fn attribute_anchor(
    source: &[Token],
    printed: &[Token],
    mapping: &[Option<usize>],
    items: &[ItemOutput],
    next: usize,
    trailing: bool,
) -> Option<AttributeAnchor> {
    let punct = |token: &Token, p| token.key == Key::Token(TokenKind::Punct(p));
    for start in 0..source.len().saturating_sub(1) {
        if !punct(&source[start], Punct::Hash) || !punct(&source[start + 1], Punct::LBracket) {
            continue;
        }
        let end = start
            + 2
            + source[start + 2..]
                .iter()
                .position(|t| punct(t, Punct::RBracket))?
            + 1;
        if next <= start || next > end || (next == end && !trailing) {
            continue;
        }
        let attribute = &source[start..end];
        // Identical attributes on other items cannot own this comment, even
        // when sorting an id first leaves both candidates without aligned tokens.
        let owner = items
            .iter()
            .filter(|item| {
                item.source.start <= source[start].span.start
                    && source[end - 1].span.end <= item.source.end
            })
            .min_by_key(|item| item.source.len());
        let (first, last) = owner.map_or((0, printed.len()), |item| {
            (
                printed.partition_point(|t| (t.span.start as usize) < item.printed.start),
                printed.partition_point(|t| (t.span.start as usize) < item.printed.end),
            )
        });
        let mut candidates = printed[first..last]
            .windows(attribute.len())
            .enumerate()
            .filter(|(_, window)| attribute.iter().zip(*window).all(|(a, b)| a.key == b.key))
            .map(|(position, _)| {
                let position = first + position;
                let score = (0..attribute.len())
                    .filter(|i| mapping[start + i] == Some(position + i))
                    .count();
                (position, score)
            })
            .collect::<Vec<_>>();
        candidates.sort_by_key(|(_, score)| std::cmp::Reverse(*score));
        let &(position, score) = candidates.first()?;
        if candidates
            .get(1)
            .is_some_and(|(_, second)| *second == score)
        {
            return None;
        }
        return Some(AttributeAnchor {
            before: (next > start).then(|| position + next - start - 1),
            after: (next < end).then(|| position + next - start),
            closed: next == end,
        });
    }
    None
}

fn line_start(text: &str, position: usize) -> usize {
    text[..position].rfind('\n').map_or(0, |i| i + 1)
}
fn line_end(text: &str, position: usize) -> usize {
    text[position..]
        .find('\n')
        .map_or(text.len(), |i| position + i)
}
fn indentation(text: &str, start: usize) -> &str {
    let line = &text[start..line_end(text, start)];
    &line[..line.len() - line.trim_start().len()]
}
fn item_start(text: &str, mut start: usize) -> usize {
    // A newly assigned id belongs to the item after its leading comment.
    while start > 0 {
        let previous = line_start(text, start - 1);
        let line = text[previous..start].trim_start();
        if !line.starts_with("#[") && !line.starts_with("///") {
            break;
        }
        start = previous;
    }
    start
}

fn same_line_gap(tokens: &[Token], before: usize, after: usize, printed: &str) -> bool {
    let end = tokens[before].span.end as usize;
    let next = tokens[after].span.start as usize;
    end <= next
        && line_start(printed, end) == line_start(printed, next)
        && printed[end..next].trim().is_empty()
}

fn grouped_gap(tokens: &[Token], before: usize) -> bool {
    let mut groups = Vec::new();
    for (index, token) in tokens[..=before].iter().enumerate() {
        match token.key {
            Key::Token(TokenKind::Punct(Punct::LParen | Punct::LBracket)) => groups.push(true),
            Key::Token(TokenKind::Punct(Punct::LBrace)) => {
                // Effect rows and shape selections can wrap within an item;
                // expression/block braces retain their statement boundaries.
                let previous = index.checked_sub(1).map(|i| &tokens[i].key);
                let shape_patch = matches!(previous, Some(Key::Token(TokenKind::Ident(name))) if name == "patch")
                    && index >= 2
                    && tokens[index - 2].key == Key::Token(TokenKind::Punct(Punct::Dot));
                groups.push(
                    shape_patch
                        || matches!(
                            previous,
                            Some(Key::Token(TokenKind::Punct(Punct::Bang | Punct::Dot)))
                        ),
                );
            }
            Key::Token(TokenKind::Punct(Punct::RParen | Punct::RBracket | Punct::RBrace)) => {
                groups.pop();
            }
            _ => {}
        }
    }
    groups.last().copied().unwrap_or(false)
}

#[derive(Default)]
struct Insertion {
    text: String,
    closing_indent: Option<String>,
    replace_until: Option<usize>,
}

pub(super) fn preserve(
    file: FileId,
    source: &str,
    mut printed: String,
    boundaries: &[Boundary],
    items: &[ItemOutput],
) -> String {
    // @ref LLP 0001.002#2-lexical-structure — comments are source
    // Keep trivia out of the AST and the lexer token contract used by sema/Pilot.
    let mut comments = Vec::new();
    let mut original = Vec::new();
    tokens(file, source, 0, source.len(), &mut comments, &mut original);
    if comments.is_empty() {
        return printed;
    }
    let mut canonical = Vec::new();
    tokens(
        file,
        &printed,
        0,
        printed.len(),
        &mut Vec::new(),
        &mut canonical,
    );
    // Generated identities add edits to every item. Sharing a Myers trace across
    // the file makes those independent edits quadratic in the number of items.
    let mut mapping = vec![None; original.len()];
    for (input, output) in alignment_chunks(&original, &canonical, items) {
        for (i, matched) in align(&original[input.clone()], &canonical[output.clone()])
            .into_iter()
            .enumerate()
        {
            mapping[input.start + i] = matched.map(|j| output.start + j);
        }
    }
    if canonical.is_empty() {
        printed.clear();
    }
    let mut insertions: BTreeMap<usize, Insertion> = BTreeMap::new();
    for comment in comments {
        let next = original.partition_point(|t| (t.span.start as usize) < comment.start);
        let mut before = (0..next).rev().find_map(|i| mapping[i]);
        let mut after = (next..original.len()).find_map(|i| mapping[i]);
        let trailing = !source[line_start(source, comment.start)..comment.start]
            .trim()
            .is_empty();
        // `id` is sorted first. Match an attribute locally so its trailing
        // comment moves with it instead of merging into another attribute's line.
        if let Some(anchor) =
            attribute_anchor(&original, &canonical, &mapping, items, next, trailing)
        {
            if anchor.closed {
                let position = line_end(
                    &printed,
                    canonical[anchor.before.unwrap()].span.end as usize,
                );
                insertions
                    .entry(position)
                    .or_default()
                    .text
                    .push_str(&format!(" {}", comment.text));
                continue;
            }
            before = anchor.before;
            after = anchor.after;
        }
        let previous_end = before.map(|i| canonical[i].span.end as usize);
        let next_start = after.map(|i| canonical[i].span.start as usize);
        let boundary = boundaries
            .iter()
            .filter(|b| {
                b.span().start as usize <= comment.start && comment.start < b.span().end as usize
            })
            .min_by_key(|b| b.span().end - b.span().start);
        let empty_block = before.zip(after).is_some_and(|(a, b)| {
            canonical[a].key == Key::Token(TokenKind::Punct(Punct::LBrace))
                && canonical[b].key == Key::Token(TokenKind::Punct(Punct::RBrace))
                && printed[canonical[a].span.end as usize..canonical[b].span.start as usize]
                    .trim()
                    .is_empty()
        });
        if empty_block {
            let position = next_start.unwrap();
            let pad = indentation(&printed, line_start(&printed, position));
            let insertion = insertions.entry(position).or_default();
            if trailing && insertion.text.is_empty() {
                insertion.text.push_str(&format!(" {}", comment.text));
            } else {
                insertion
                    .text
                    .push_str(&format!("\n{pad}  {}", comment.text));
            }
            insertion.closing_indent = Some(pad.into());
        } else if trailing
            && previous_end.is_some_and(|end| {
                next_start.is_none_or(|next| line_start(&printed, next) > line_start(&printed, end))
            })
        {
            let position = line_end(&printed, previous_end.unwrap());
            insertions
                .entry(position)
                .or_default()
                .text
                .push_str(&format!(" {}", comment.text));
        } else if before.zip(after).is_some_and(|(a, b)| {
            same_line_gap(&canonical, a, b, &printed)
                && ((matches!(boundary, Some(Boundary::Item(_)))
                    && (trailing || grouped_gap(&canonical, a)))
                    || (canonical[a].key == Key::Token(TokenKind::Punct(Punct::RBrace))
                        && canonical[b].key == Key::Token(TokenKind::Keyword("else"))))
        }) {
            // A joined declaration or `} else` line must split before its next
            // token to keep a trailing comment attached to the authored token.
            let position = previous_end.unwrap();
            let pad = indentation(&printed, line_start(&printed, position));
            let insertion = insertions.entry(position).or_default();
            if trailing && insertion.text.is_empty() {
                insertion.text.push_str(&format!(" {}", comment.text));
            } else {
                insertion
                    .text
                    .push_str(&format!("\n{pad}  {}", comment.text));
            }
            let is_else =
                after.is_some_and(|i| canonical[i].key == Key::Token(TokenKind::Keyword("else")));
            insertion.closing_indent = Some(if is_else {
                pad.into()
            } else {
                format!("{pad}  ")
            });
            insertion.replace_until = next_start;
        } else {
            // Hoist collapsed expression trivia to the nearest containing
            // statement/item, rather than into a continuation or `} else` line.
            let mut position = next_start.or(previous_end).unwrap_or(printed.len());
            // Paired bindings acquire a `let`: their matched name is mid-line
            // but still starts the following statement, rather than the item.
            let following_statement = !trailing
                && original.get(next).is_some_and(|token| {
                    boundaries.iter().any(|boundary| {
                    matches!(boundary, Boundary::Statement(span) if span.start == token.span.start)
                })
                });
            if !following_statement
                && !printed[line_start(&printed, position)..position]
                    .trim()
                    .is_empty()
            {
                if let Some(boundary) = boundary {
                    let first = original.partition_point(|t| t.span.start < boundary.span().start);
                    if let Some(index) = (first..next).find_map(|i| mapping[i]) {
                        position = canonical[index].span.start as usize;
                    }
                }
            }
            let mut start = line_start(&printed, position);
            if after.is_none() && !trailing {
                start = printed.len();
            }
            let mut pad = indentation(&printed, start).to_string();
            if next_start == Some(position)
                && after.is_some_and(|i| {
                    canonical[i].key == Key::Token(TokenKind::Punct(Punct::RBrace))
                })
                && printed[start..position].trim().is_empty()
            {
                pad.push_str("  ");
            }
            start = item_start(&printed, start);
            insertions
                .entry(start)
                .or_default()
                .text
                .push_str(&format!("{pad}{}\n", comment.text));
        }
    }
    for (position, insertion) in insertions.into_iter().rev() {
        let mut text = insertion.text;
        if let Some(pad) = insertion.closing_indent {
            text.push_str(&format!("\n{pad}"));
        }
        printed.replace_range(position..insertion.replace_until.unwrap_or(position), &text);
    }
    printed
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::printer::{Printer, print_file_with_source};

    fn check_alignment_chunks(prefix: &str, signature: &str, suffix: &str, chunk_count: usize) {
        let mut source = format!("// keep\n{prefix}");
        for i in 0..2_000 {
            source.push_str(&format!("fn f{i}{signature}\n"));
        }
        source.push_str(suffix);
        let mut diagnostics = Diagnostics::new();
        let (mut file, _) = crate::parse_file(FileId(0), &source, 0, &mut diagnostics);
        assert!(!diagnostics.has_errors());
        crate::assign_ids(&mut file, "repro_big.lsr");
        let printer = Printer {
            source: Some(&source),
            ..Printer::default()
        };
        let printed = printer.print_file(&file);
        let mut original = Vec::new();
        let mut canonical = Vec::new();
        tokens(
            file.file,
            &source,
            0,
            source.len(),
            &mut Vec::new(),
            &mut original,
        );
        tokens(
            file.file,
            &printed,
            0,
            printed.len(),
            &mut Vec::new(),
            &mut canonical,
        );
        let chunks = alignment_chunks(&original, &canonical, &printer.item_outputs.borrow());
        assert_eq!(chunks.len(), chunk_count);
        // Bound every Myers trace independently of the number of functions.
        assert!(chunks.iter().all(|(a, b)| a.len() + b.len() <= 32));
        assert_eq!(
            chunks.iter().map(|(a, _)| a.len()).sum::<usize>(),
            original.len()
        );
        assert_eq!(
            chunks.iter().map(|(_, b)| b.len()).sum::<usize>(),
            canonical.len()
        );

        let first = print_file_with_source(&file, &source);
        assert!(first.starts_with("// keep\n#[id("));
        let (second, _) = crate::parse_file(file.file, &first, 0, &mut diagnostics);
        assert!(!diagnostics.has_errors());
        assert_eq!(print_file_with_source(&second, &first), first);
    }

    #[test]
    fn repro_big_aligns_per_item_when_identities_are_generated() {
        check_alignment_chunks("", "() {}", "", 2_000);
        check_alignment_chunks("impl T {\n", "(self) {}", "}\n", 2_002);
        check_alignment_chunks("trait T {\n", "(self) {}", "}\n", 2_002);
        check_alignment_chunks("resource T {\nslot: i53\n", "(self)", "}\n", 2_003);
    }
}
