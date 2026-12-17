//! @ref LLP 0045.000.000#revision — even a call-shaped token pair can
//! change guard selection. Expose ordinary grouped predicates before
//! analyzing reads, indexed edits or calls. Keep original formatter rows.
use super::expressions::{close, name};
use super::{Result, TokenKind, lex};

fn token_is(s: &str, kind: TokenKind) -> bool {
    lex(s)
        .first()
        .is_some_and(|token| token.kind == kind && token.text(s) == s)
}

pub(super) fn variable(s: &str) -> bool {
    name(s) && !matches!(s, "and" | "or" | "not") && token_is(s, TokenKind::Ident)
}

fn atom(s: &str) -> bool {
    variable(s) || token_is(s, TokenKind::IntLit)
}

// Both edges must delimit a whole comparison. In particular, never
// reinterpret part of a+b in (...) or an arithmetic interval endpoint.
fn begins_after(prev: &str) -> bool {
    matches!(
        prev,
        "if" | "while"
            | "return"
            | "and"
            | "or"
            | "requires"
            | "ensures"
            | "invariant"
            | "="
            | ":"
            | "("
            | "["
            | ","
    )
}

fn ends_before(next: Option<&&str>) -> bool {
    matches!(next, None | Some(&("and" | "or" | ":" | ")" | "]" | ",")))
}

fn membership<'a>(
    receiver: &[&'a str],
    t: &[&'a str],
    out: &mut Vec<&'a str>,
    notices: &mut Vec<String>,
) -> Result<usize> {
    let end = 2 + close(&t[2..])?;
    let values: Vec<_> = t[3..end].split(|w| *w == ",").collect();
    if !variable(t[0])
        || !variable(receiver[0])
        || !(2..=16).contains(&values.len())
        || !ends_before(t.get(end + 1))
    {
        return Err("use a name or name.field before in (a, b) with 2 to 16 alternatives".into());
    }
    let mut integers = Vec::new();
    out.push("(");
    for (i, value) in values.iter().enumerate() {
        let [v] = *value else {
            return Err(
                "bind each membership alternative to a name or use an integer literal".into(),
            );
        };
        if !atom(v) {
            return Err("expected a name or integer literal in membership test".into());
        }
        if !name(v) {
            if values[..i].contains(value) {
                return Err(format!("repeated integer literal {v} in membership test"));
            }
            // @ref LLP 0046.047.002#revision — keep acceptance and the
            // canonical parse diagnostic. Never compare fallback values.
            integers.push(crate::parser_stmt::parse_int_literal(v).map(|n| (n, *v)));
        }
        if i != 0 {
            out.push("or");
        }
        out.extend_from_slice(receiver);
        out.extend(["==", *v]);
    }
    out.push(")");
    if integers.iter().all(Option::is_some) {
        let mut seen = std::collections::BTreeMap::new();
        for (n, v) in integers.into_iter().flatten() {
            if let Some(previous) = seen.insert(n, v) {
                notices.push(format!(
                    "membership alternatives {previous} and {v} both mean {n}"
                ));
            }
        }
    }
    Ok(end + 1)
}

pub(super) fn expand(tokens: &mut Vec<&str>, notices: &mut Vec<String>) -> Result<()> {
    let mut out = Vec::new();
    let mut copied = 0;
    let mut i = 1;
    while i + 2 < tokens.len() {
        let t = &tokens[i..];
        if !matches!(t[1], "in" | "<" | "<=") {
            i += 1;
            continue;
        }
        // Unary negation can wrap the predicate, but cannot start a
        // second comparison on the right of an unparenthesized one.
        // @ref LLP 0045.001.000#revision — a single projection from
        // a name is pure. Check the boundary before the whole receiver
        // so we never duplicate a call, an indexed read or a partial sum.
        let member = t[1..].starts_with(&["in", "("]);
        // Expansion receives whole statements. An expression at
        // offset zero has no introducing token. Let the statement
        // parser diagnose that case just as it does for a bare name.
        let start = if member && i >= 2 && tokens[i - 1] == "." {
            i - 2
        } else {
            i
        };
        let mut prefix = &tokens[..start];
        while let Some(rest) = prefix.strip_suffix(&["not"]) {
            prefix = rest;
        }
        if !prefix.last().is_some_and(|prev| begins_after(prev)) {
            if member && tokens[..start].last().is_some_and(|&word| word != "for") {
                return Err("use a bare name before in or one field of a name, binding calls or indexed reads first".into());
            }
            i += 1;
            continue;
        }
        if member {
            out.extend_from_slice(&tokens[copied..start]);
            i += membership(&tokens[start..=i], t, &mut out, notices)?;
            copied = i;
            continue;
        }
        // @ref LLP 0045.000.001#revision — keep both guards visible.
        if let [lo, first @ ("<" | "<="), x, last @ ("<" | "<="), hi, ..] = t
            && ends_before(t.get(5))
            && variable(x)
            && atom(lo)
            && atom(hi)
        {
            let reversed = if *first == "<" { ">" } else { ">=" };
            out.extend_from_slice(&tokens[copied..i]);
            out.extend(["(", *x, reversed, *lo, "and", *x, *last, *hi, ")"]);
            i += 5;
            copied = i;
            continue;
        }
        i += 1;
    }
    if copied != 0 {
        out.extend_from_slice(&tokens[copied..]);
        *tokens = out;
    }
    Ok(())
}
