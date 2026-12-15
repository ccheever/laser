//! @ref LLP 0034.007#then-edits — compare lexical parents before owner
//! expansion. Matching source lines is evidence for review, never equivalence.
use crate::jstr;
use laser_syntax::{
    TokenKind,
    compact::{SourceMap, lower_mapped},
    lex,
};
use std::{collections::BTreeMap, fs};

fn load(path: &str) -> Result<SourceMap, String> {
    if !path.ends_with(".lsrk") {
        return Err(format!("expected a K source file, got {path}"));
    }
    let source = fs::read_to_string(path).map_err(|e| format!("{path} {e}"))?;
    lower_mapped(&source)
        .map(|(_, _, map)| map)
        .map_err(|e| format!("{path} {e}"))
}

type Lines<'a> = Vec<(usize, Vec<&'a str>)>;

fn lines(map: &SourceMap) -> Lines<'_> {
    map.source
        .lines()
        .enumerate()
        .filter_map(|(i, text)| {
            let tokens = lex(text)
                .into_iter()
                .filter(|t| {
                    !matches!(
                        t.kind,
                        TokenKind::Whitespace | TokenKind::Comment | TokenKind::Eof
                    )
                })
                .map(|t| t.text(text))
                .collect::<Vec<_>>();
            (!tokens.is_empty()).then_some((i + 1, tokens))
        })
        .collect()
}

fn unique<'s>(lines: &'s Lines<'s>) -> BTreeMap<&'s [&'s str], Option<usize>> {
    let mut index = BTreeMap::new();
    for (n, tokens) in lines {
        index
            .entry(tokens.as_slice())
            .and_modify(|hit| *hit = None)
            .or_insert(Some(*n));
    }
    index
}

fn align(old: &Lines<'_>, new: &Lines<'_>) -> BTreeMap<usize, usize> {
    // With identical code lines in order, even two identical returns have
    // a position. Across content changes do not guess between duplicates.
    if old.iter().map(|x| &x.1).eq(new.iter().map(|x| &x.1)) {
        return old.iter().zip(new).map(|(a, b)| (a.0, b.0)).collect();
    }
    let right = unique(new);
    unique(old)
        .into_iter()
        .filter_map(|(tokens, old)| Some((old?, (*right.get(tokens)?)?)))
        .collect()
}

fn show(map: &SourceMap, line: Option<usize>) -> String {
    let Some(row) = line.and_then(|n| map.line(n)) else {
        return "file scope".to_owned();
    };
    let s = &map.source[row.span.start as usize..row.span.end as usize];
    format!("line {}  {s}", row.line)
}

fn number(n: Option<usize>) -> String {
    n.map_or_else(|| "null".to_owned(), |i| i.to_string())
}

pub(super) fn query(paths: &[&str], json: bool) -> i32 {
    let [before, after] = paths else {
        eprintln!("usage: laser query parents <before.lsrk> <after.lsrk> [--json]");
        return 2;
    };
    let (old, new) = match (load(before), load(after)) {
        (Ok(a), Ok(b)) => (a, b),
        (Err(e), _) | (_, Err(e)) => {
            eprintln!("{e}");
            return 2;
        }
    };
    let a = lines(&old);
    let b = lines(&new);
    let matched = align(&a, &b);
    let mut changes = Vec::new();
    let mut unresolved = 0;
    for (&i, &j) in &matched {
        let from = old.line(i).and_then(|o| o.parent);
        let to = new.line(j).and_then(|o| o.parent);
        match (from, to) {
            (None, None) => continue,
            (Some(p), Some(q)) if matched.get(&p) == Some(&q) => continue,
            (Some(p), Some(_)) if !matched.contains_key(&p) => {
                unresolved += 1;
                continue;
            }
            _ => {}
        }
        changes.push((i, j, from, to));
    }
    let left = a.len() - matched.len();
    let right = b.len() - matched.len();
    if json {
        let items = changes
            .iter()
            .map(|(i, j, from, to)| {
                format!(
                    r#"{{"old_line":{i},"new_line":{j},"old_parent":{},"new_parent":{}}}"#,
                    number(*from),
                    number(*to)
                )
            })
            .collect::<Vec<_>>()
            .join(",");
        println!(
            r#"{{"scope":"lexical","old_revision":{},"new_revision":{},"matched":{},"unmatched_old":{left},"unmatched_new":{right},"unresolved":{unresolved},"changes":[{items}]}}"#,
            jstr(&laser_sunfish::blake3_hex(old.source.as_bytes())),
            jstr(&laser_sunfish::blake3_hex(new.source.as_bytes())),
            matched.len()
        );
    } else {
        for (_, j, from, to) in &changes {
            println!("  {}", show(&new, Some(*j)));
            println!("    before  {}", show(&old, *from));
            println!("    after   {}", show(&new, *to));
        }
        println!(
            "Lexical parent changes {}  |  matched {}  |  unmatched before {left}, after {right}  |  unresolved {unresolved}",
            changes.len(),
            matched.len()
        );
    }
    0
}
