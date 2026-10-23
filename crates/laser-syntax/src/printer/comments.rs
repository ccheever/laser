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
    literal_end: Option<u32>,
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
                    literal_end: Some(token.span.end),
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
                    literal_end: None,
                });
            }
            kind => {
                let literal_end = matches!(kind, TokenKind::Str(_) | TokenKind::Bytes(_))
                    .then_some(token.span.end);
                out.push(Token {
                    key: Key::Token(kind),
                    span: token.span,
                    literal_end,
                });
            }
        }
    }
}

// Myers alignment accounts for generated ids/forms, reordered attributes, and
// canonical parentheses/commas without relying on the spelling of literals.
// Each visited diagonal and each token comparison costs one unit. Compact
// traces therefore store at most 65,536 isizes (512 KiB on a 64-bit host),
// even for one function with tens of thousands of inserted `let` tokens.
const ALIGNMENT_WORK_BUDGET: usize = 65_536;

fn align(source: &[Token], printed: &[Token]) -> Option<Vec<Option<usize>>> {
    let limit = source.len() + printed.len();
    // Reaching distance d already visits at least d*(d+1)/2 diagonals.
    let max_distance = limit.min(2 * ALIGNMENT_WORK_BUDGET.isqrt());
    let offset = max_distance as isize + 1;
    let mut frontier = vec![0; 2 * max_distance + 3];
    let mut work = 0;
    let mut trace: Vec<Vec<isize>> = Vec::new();
    for distance in 0..=max_distance as isize {
        let mut step = Vec::new();
        for diagonal in (-distance..=distance).step_by(2) {
            work += 1;
            if work > ALIGNMENT_WORK_BUDGET {
                return None;
            }
            let index = (offset + diagonal) as usize;
            let mut x = if diagonal == -distance
                || (diagonal != distance && frontier[index - 1] < frontier[index + 1])
            {
                frontier[index + 1]
            } else {
                frontier[index - 1] + 1
            };
            let mut y = x - diagonal;
            while x < source.len() as isize && y < printed.len() as isize {
                work += 1;
                if work > ALIGNMENT_WORK_BUDGET {
                    return None;
                }
                if source[x as usize].key != printed[y as usize].key {
                    break;
                }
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
                return Some(mapping);
            }
        }
        trace.push(step);
    }
    None
}

struct AttributeAnchor {
    before: Option<usize>,
    after: Option<usize>,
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
// Nested literal intervals are covered by their outer template. In particular,
// a template hole remains protected even when it contains a multiline block.
fn literal_ranges(tokens: &[Token]) -> Vec<Range<usize>> {
    let mut ranges: Vec<Range<usize>> = Vec::new();
    for token in tokens {
        if let Some(end) = token.literal_end {
            let start = token.span.start as usize;
            if ranges.last().is_none_or(|range| start >= range.end) {
                ranges.push(start..end as usize);
            }
        }
    }
    ranges
}

fn literal_open(ranges: &[Range<usize>], position: usize) -> bool {
    let next = ranges.partition_point(|range| range.start < position);
    next > 0 && position < ranges[next - 1].end
}

fn hoist_position(
    comment: usize,
    original: &[Token],
    canonical: &[Token],
    mapping: &[Option<usize>],
    boundaries: &[Boundary],
    items: &[ItemOutput],
    printed: &str,
) -> usize {
    let mut enclosing = boundaries
        .iter()
        .filter(|b| b.span().start as usize <= comment && comment < b.span().end as usize)
        .collect::<Vec<_>>();
    enclosing.sort_by_key(|b| b.span().len());
    for boundary in enclosing {
        let span = boundary.span();
        let position = match boundary {
            Boundary::Item(_) => items
                .iter()
                .find(|item| item.source == span)
                .map(|item| item.printed.start),
            Boundary::Statement(_) => {
                let first = original.partition_point(|t| t.span.start < span.start);
                let last = original.partition_point(|t| t.span.start < span.end);
                mapping[first..last]
                    .iter()
                    .flatten()
                    .next()
                    .map(|&i| canonical[i].span.start as usize)
            }
        };
        if let Some(position) = position {
            return line_start(printed, position);
        }
    }
    // Leading/trailing file trivia has no enclosing item.
    items
        .iter()
        .filter(|item| comment <= item.source.start as usize)
        .min_by_key(|item| item.printed.start)
        .map_or(printed.len(), |item| item.printed.start)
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
    let literals = literal_ranges(&canonical);
    let mut mapping = vec![None; original.len()];
    let mut skipped = Vec::new();
    for (input, output) in alignment_chunks(&original, &canonical, items) {
        if let Some(aligned) = align(&original[input.clone()], &canonical[output.clone()]) {
            for (i, matched) in aligned.into_iter().enumerate() {
                mapping[input.start + i] = matched.map(|j| output.start + j);
            }
        } else {
            // The chunk's first item includes its generated metadata. No partial
            // alignment escapes: every comment in this chunk takes this anchor.
            let first = canonical
                .get(output.start)
                .map_or(0, |t| t.span.start as usize);
            let last = output
                .end
                .checked_sub(1)
                .map_or(first, |i| canonical[i].span.end as usize);
            let position = items
                .iter()
                .filter(|item| item.printed.start <= first && last <= item.printed.end)
                .min_by_key(|item| item.printed.len())
                .map_or(line_start(&printed, first), |item| item.printed.start);
            skipped.push((input, position));
        }
    }
    if canonical.is_empty() {
        printed.clear();
    }
    let mut insertions: BTreeMap<usize, String> = BTreeMap::new();
    for comment in comments {
        let next = original.partition_point(|t| (t.span.start as usize) < comment.start);
        let trailing = !source[line_start(source, comment.start)..comment.start]
            .trim()
            .is_empty();
        let skipped_position = skipped
            .iter()
            .find(|(input, _)| input.contains(&next) || (trailing && input.end == next))
            .map(|(_, position)| *position);
        if skipped_position.is_none() {
            // Only the immediately adjacent source token may supply a trivial
            // anchor. Searching past deleted tokens can cross a join or literal.
            let mut before = next.checked_sub(1).and_then(|i| mapping[i]);
            let mut after = mapping.get(next).copied().flatten();
            if let Some(anchor) =
                attribute_anchor(&original, &canonical, &mapping, items, next, trailing)
            {
                before = anchor.before;
                after = anchor.after;
            }
            if trailing {
                if let Some(index) = before {
                    let end = canonical[index].span.end as usize;
                    if !literal_open(&literals, end)
                        && printed[end..line_end(&printed, end)].trim().is_empty()
                    {
                        insertions
                            .entry(end)
                            .or_default()
                            .push_str(&format!(" {}", comment.text));
                        continue;
                    }
                }
            } else if let Some(index) = after {
                let position = canonical[index].span.start as usize;
                let mut start = line_start(&printed, position);
                if printed[start..position].trim().is_empty() {
                    // An own-line comment before an item goes above the item's
                    // attribute lines, generated `#[id]` included, so a file's
                    // leading `//!` directives stay first.
                    while start > 0 {
                        let prev_start = line_start(&printed, start - 1);
                        let prev = printed[prev_start..start].trim();
                        if prev.starts_with("#[") && prev.ends_with(']') {
                            start = prev_start;
                        } else {
                            break;
                        }
                    }
                    let pad = indentation(&printed, start);
                    insertions
                        .entry(start)
                        .or_default()
                        .push_str(&format!("{pad}{}\n", comment.text));
                    continue;
                }
            }
        }
        let position = skipped_position.unwrap_or_else(|| {
            hoist_position(
                comment.start,
                &original,
                &canonical,
                &mapping,
                boundaries,
                items,
                &printed,
            )
        });
        let pad = indentation(&printed, position);
        insertions
            .entry(position)
            .or_default()
            .push_str(&format!("{pad}{}\n", comment.text));
    }
    for (position, text) in insertions.into_iter().rev() {
        printed.insert_str(position, &text);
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
        assert!(first.starts_with("// keep\n") || first.contains("\n// keep\n"), "{first}");
        super::super::tests::invariants::assert_preserved(&source, &first);
    }

    #[test]
    fn repro_big_aligns_per_item_when_identities_are_generated() {
        check_alignment_chunks("", "() {}", "", 2_000);
        check_alignment_chunks("impl T {\n", "(self) {}", "}\n", 2_002);
        check_alignment_chunks("trait T {\n", "(self) {}", "}\n", 2_002);
        check_alignment_chunks("resource T {\nslot: i53\n", "(self)", "}\n", 2_003);
    }

    #[test]
    fn twenty_thousand_paired_bindings_use_the_budget_and_hoist_the_whole_chunk() {
        let mut source = "fn f() {\n".to_string();
        for i in 0..20_000 {
            let value = if i == 10_000 { "(1 // budget\n)" } else { "1" };
            source.push_str(&format!("let a{i} = {value}, b{i} = 2\n"));
        }
        source.push_str("}\n");
        let mut diagnostics = Diagnostics::new();
        let (mut file, _) = crate::parse_file(FileId(0), &source, 0, &mut diagnostics);
        assert!(!diagnostics.has_errors(), "{:?}", diagnostics.items);
        crate::assign_ids(&mut file, "paired.lsr");
        let printed = crate::printer::print_file(&file);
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
        assert!(align(&original, &canonical).is_none());
        let first = print_file_with_source(&file, &source);
        assert!(first.starts_with("// budget\n#[id("));
        super::super::tests::invariants::assert_preserved(&source, &first);
    }
}
