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

fn variable(s: &str) -> bool {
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

fn membership<'a>(t: &[&'a str], out: &mut Vec<&'a str>) -> Result<usize> {
    let end = 2 + close(&t[2..])?;
    let values: Vec<_> = t[3..end].split(|w| *w == ",").collect();
    if !variable(t[0]) || !(2..=16).contains(&values.len()) || !ends_before(t.get(end + 1)) {
        return Err("use a name in (a, b) with 2 to 16 alternatives".into());
    }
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
        if !name(v) && values[..i].contains(value) {
            return Err(format!("repeated integer literal {v} in membership test"));
        }
        if i != 0 {
            out.push("or");
        }
        out.extend([t[0], "==", *v]);
    }
    out.push(")");
    Ok(end + 1)
}

pub(super) fn expand(tokens: &mut Vec<&str>) -> Result<()> {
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
        let mut prefix = &tokens[..i];
        while let Some(rest) = prefix.strip_suffix(&["not"]) {
            prefix = rest;
        }
        if !prefix.last().is_some_and(|prev| begins_after(prev)) {
            if t[1..].starts_with(&["in", "("]) && tokens[i - 1] != "for" {
                return Err("use a bare name before in, binding calls or reads first".into());
            }
            i += 1;
            continue;
        }
        if t[1..].starts_with(&["in", "("]) {
            out.extend_from_slice(&tokens[copied..i]);
            i += membership(t, &mut out)?;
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
