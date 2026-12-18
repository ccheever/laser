//! Experimental K input for single-file Beam. Keep the canonical parser, IR and
//! verifier downstream. No K syntax is recognized in ordinary Beam modules.
//! @ref LLP 0011.000#2-locked-canonical-beam-grammar-ll1-lossless-cst — preserve the contract boundary
mod assembly;
mod layout;
mod groups;
mod machine;
mod modular;
pub use modular::ModularLanes;
mod reverse;
mod rows;
pub use reverse::ReverseLoop;
pub use machine::{MachineInput, MachineLeaf, MachineLocation, ResultStores};
pub use assembly::{AsmVariant, Instruction as AsmInstruction, Operand as AsmOperand};
mod choices;
mod expressions;
mod predicates;
mod host;
pub use host::{HostOperation, has_host, lower_host, native_host};
mod imports;
pub use imports::{
    BUNDLED_FMT, ImportRow, NativeModule, ScriptHeader, has_native_import, lower_native_module, lower_native_selection,
    module_name, script_header,
};
mod fixed;
mod owners;
pub mod storage;
mod origins;
pub use origins::{SourceMap, Origin};
pub use owners::{HostOwner, host_owner, native_owner};
mod statements;
#[cfg(test)]
mod tests;

use super::{TokenKind, lex, parse};
use expressions::{expr, signature};
use statements::Emitter;
type Result<T> = std::result::Result<T, String>;

const MAX_DEPTH: usize = 64;

struct Line<'s> {
    notices: Vec<String>,
    declaration: Option<usize>,
    number: usize,
    depth: usize,
    tokens: Vec<&'s str>,
    machine: Option<&'s str>,
    comment: Option<&'s str>,
}

fn lines(src: &str) -> Result<Vec<Line<'_>>> {
    let mut style = None;
    let mut suite = false;
    let mut out = Vec::new();
    for (j, raw) in src.lines().enumerate() {
        let number = j + 1;
        let content = raw.trim_start_matches([' ', '\t']);
        let indent = &raw[..raw.len() - content.len()];
        let fail = |msg: &str| format!("K line {number}: {msg}");
        if content.is_empty() {
            out.push(Line {
                notices: vec![],
                declaration: None,
                number,
                depth: 0,
                tokens: vec![],
                machine: None,
                comment: None,
            });
            continue;
        }
        let tabs = indent.starts_with('\t');
        if !indent.is_empty()
            && (indent.contains(if tabs { ' ' } else { '\t' })
                || *style.get_or_insert(tabs) != tabs)
        {
            return Err(fail(
                "mixed indentation. Use one tab or two spaces per level throughout the file",
            ));
        }
        if !tabs && indent.len() % 2 != 0 {
            return Err(fail("expected pairs of spaces"));
        }
        let depth = if tabs { indent.len() } else { indent.len() / 2 };
        if depth > MAX_DEPTH {
            return Err(fail("block nesting exceeds 64 levels"));
        }
        // @ref LLP 0049.018.000#revision — an immediate or lane suffix
        // is not a K expression. Keep its spelling through validation.
        if suite && depth >= 2 && !content.starts_with("//") {
            if depth != 2 {
                return Err(fail("expected one level below the assembly header"));
            }
            let (text, comment) = match content.find("//") {
                Some(i) => (&content[..i], Some(&content[i..])),
                None => (content, None),
            };
            out.push(Line {
                notices: vec![],
                declaration: None,
                number,
                depth,
                tokens: vec![],
                machine: Some(text.trim_end_matches(' ')),
                comment,
            });
            continue;
        }
        let mut tokens = vec![];
        let mut brackets = vec![];
        let mut comment = None;
        for tok in lex(content) {
            let word = tok.text(content);
            match tok.kind {
                TokenKind::Whitespace | TokenKind::Eof => continue,
                TokenKind::Comment => {
                    comment = Some(word);
                    break;
                }
                TokenKind::LParen => brackets.push(")"),
                TokenKind::LBracket => brackets.push("]"),
                TokenKind::RParen | TokenKind::RBracket => {
                    if brackets.pop() != Some(word) {
                        return Err(fail("mismatched delimiter"));
                    }
                }
                TokenKind::InvalidNumber => return Err(fail(crate::lexer::NUMBER_SUFFIX)),
                TokenKind::Error | TokenKind::LBrace | TokenKind::RBrace | TokenKind::FatArrow => {
                    return Err(fail("unexpected token in K"));
                }
                _ => {}
            }
            if word.starts_with("__k") {
                return Err(fail("the __k prefix is reserved for lowering"));
            }
            if brackets.len() > 64 {
                return Err(fail("expression nesting exceeds 64 levels"));
            }
            tokens.push(word);
        }
        if !brackets.is_empty() {
            return Err(fail("close delimiters on the same line"));
        }
        if !tokens.is_empty() {
            suite = depth == 1 && rows::opener(&tokens);
        }
        out.push(Line {
            notices: vec![],
            declaration: None,
            number,
            depth,
            tokens,
            machine: None,
            comment,
        });
    }
    Ok(out)
}

// @ref LLP 0038.006#same-level-alternatives — expand before loan and owner
// analysis. The formatter and source map continue to see physical rows.
fn expand_chains(rows: Vec<Line<'_>>) -> Result<Vec<Line<'_>>> {
    if !rows
        .iter()
        .any(|row| row.tokens.starts_with(&["else", "if"]))
    {
        return Ok(rows);
    }
    let mut out = Vec::with_capacity(rows.len());
    let mut open = [false; MAX_DEPTH + 1];
    // One extra level per alternative. Equal depths are one chain.
    let mut levels = Vec::new();
    for mut row in rows {
        let Some(&head) = row.tokens.first() else {
            out.push(row);
            continue;
        };
        let d = row.depth;
        let chain = row.tokens.starts_with(&["else", "if"]);
        if chain && (d == 0 || !open[d]) {
            return Err(format!(
                "K line {}: expected an if at the same indentation",
                row.number
            ));
        }
        open[d + 1..].fill(false);
        open[d] = head == "if" || chain;
        while levels
            .last()
            .is_some_and(|&n| n > d || (n == d && head != "else"))
        {
            levels.pop();
        }
        row.depth += levels.len();
        if chain {
            out.push(Line {
                notices: vec![],
                declaration: row.declaration,
                number: row.number,
                depth: row.depth,
                tokens: vec!["else", ":"],
                machine: None,
                comment: None,
            });
            levels.push(d);
            row.depth += 1;
            row.tokens.remove(0);
        }
        if row.depth > MAX_DEPTH {
            return Err(format!(
                "K line {}: block nesting exceeds 64 levels",
                row.number
            ));
        }
        out.push(row);
    }
    Ok(out)
}

/// Resolve shorthand before owners rename fields and fixed loans split
/// parameters. The formatter reads the unexpanded tokens from `lines`.
fn program_lines(src: &str) -> Result<Vec<Line<'_>>> {
    let mut rows = lines(src)?;
    if let Some(r) = rows.iter().find(|r| r.tokens.starts_with(&["extern", "fn"])) {
        return Err(format!("K line {}: host operations need standalone check or build --host", r.number));
    }
    if let Some(row) = rows.iter().find(|r| r.depth == 0 && r.tokens.first() == Some(&"from")) {
        return Err(format!("K line {}: imports require a native K project or a script entry", row.number));
    }
    expressions::prepare_calls(&mut rows)?;
    Ok(rows)
}

/// Translates the opt-in K surface to a normal, parse-checked Beam module.
pub fn lower(src: &str) -> Result<String> {
    lower_with_asm(src).map(|(beam, _)| beam)
}

/// The returned Beam text is always the portable implementation.
pub fn lower_with_asm(src: &str) -> Result<(String, Vec<AsmVariant>)> {
    let (lowered, variants) = translate(program_lines(src)?, &mut SourceMap::default())?;
    Ok((lowered.text, variants))
}

/// Keep source locations for diagnostics and semantic queries, outside the IR hash.
pub fn lower_mapped(src: &str) -> Result<(String, Vec<AsmVariant>, SourceMap)> {
    let rows = program_lines(src)?;
    let mut map = SourceMap::new(src, &rows);
    let (beam, variants) = translate(rows, &mut map)?;
    Ok((beam.text, variants, map))
}

/// @ref LLP 0046.023#revision — test the same parsed rows that
/// trigger owner expansion. Never drop an alternative in translation.
pub fn lower_selection(src: &str) -> Result<(String, Vec<AsmVariant>)> {
    lower_selection_mapped(src).map(|(text, variants, _)| (text, variants))
}

/// @ref LLP 0049.008#proposal — keep the map from this exact
/// translation when explaining a machine selection.
pub fn lower_selection_mapped(src: &str) -> Result<(String, Vec<AsmVariant>, SourceMap)> {
    let rows = program_lines(src)?;
    if rows.iter().any(|r| r.tokens.first() == Some(&"owner")) {
        return Err("--prove-asm excludes owners".into());
    }
    let mut map = SourceMap::new(src, &rows);
    let (beam, variants) = translate(rows, &mut map)?;
    Ok((beam.text, variants, map))
}

/// @ref LLP 0043.039.000#revision — a single ordinary K input, without
/// private owner expansion or competing target-specific implementations.
pub fn lower_join_input(src: &str) -> Result<(String, crate::FileAst, SourceMap)> {
    let rows = program_lines(src)?;
    if let Some(r) = rows.iter().find(|r| r.tokens.first() == Some(&"owner")) {
        return Err(format!("K line {}: --join-beam excludes owners", r.number));
    }
    let mut map = SourceMap::new(src, &rows);
    let (beam, variants) = translate(rows, &mut map)?;
    if !variants.is_empty() {
        return Err("--join-beam excludes assembly".into());
    }
    Ok((beam.text, beam.ast, map))
}

// Use the checked syntax tree for graph discovery before dropping the body.
struct Lowered {
    text: String,
    ast: crate::FileAst,
}

fn translate(rows: Vec<Line<'_>>, map: &mut SourceMap) -> Result<(Lowered, Vec<AsmVariant>)> {
    let (rows, variants) = assembly::extract(rows)?;
    let mut input = expand_chains(rows)?;
    let beam = if input.iter().any(|row| row.tokens.first() == Some(&"owner")) {
        owners::lower(&input, map)?
    } else {
        let ops = fixed::expand(&mut input)?;
        let mut text = String::new();
        ops.emit(&mut text);
        lower_lines(input, text, map)?
    };
    Ok((beam, variants))
}

// @ref LLP 0036.001#private-literal — Beam's decoder accepts unknown
// escapes as plain bytes. Reject ambiguous source before handing it over.
fn byte_literal(word: &str) -> bool {
    let Some(body) = word.strip_prefix("b\"").and_then(|s| s.strip_suffix('"')) else {
        return false;
    };
    let mut bytes = body.bytes();
    while let Some(b) = bytes.next() {
        match b {
            b'\\' => match bytes.next() {
                Some(b'0' | b'n' | b'r' | b't' | b'\\' | b'"') => {}
                Some(b'x') => {
                    for _ in 0..2 {
                        if !bytes.next().is_some_and(|d| d.is_ascii_hexdigit()) {
                            return false;
                        }
                    }
                }
                _ => return false,
            },
            b' '..=b'~' if b != b'"' => {}
            _ => return false,
        }
    }
    true
}

// @ref LLP 0043.027.002#complete-expression — never print generated
// names, change precedence or offer half a correction on two shifts.
fn shift_grouping(row: &Line<'_>, beam: &str, span: crate::Span) -> Option<String> {
    if row.comment.is_some() {
        return None;
    }
    let expr = match row.tokens.as_slice() {
        ["return", value @ ..]
        | ["let" | "var", _, "=", value @ ..]
        | ["let" | "var", _, ":", _, "=", value @ ..]
        | [_, "=", value @ ..] => value,
        ["if" | "while", rest @ ..] => &rest[..rest.iter().position(|t| *t == ":")?],
        _ => return None,
    };
    let range = span.start as usize..span.end as usize;
    let original = expr.concat();
    if original.len() > 80
        || beam.get(range.clone())?.split_whitespace().collect::<String>() != original
    {
        return None;
    }
    let cmp = expr
        .iter()
        .position(|t| matches!(*t, "==" | "!=" | "<" | ">" | "<=" | ">="))?;
    let atom = |s: &str| s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_');
    let side = |words: &[&str]| match words {
        [a] if atom(a) => Some(a.to_string()),
        [a, "<<" | ">>", b] if atom(a) && atom(b) => Some(format!("({})", words.concat())),
        _ => None,
    };
    let fix = format!(
        "{}{}{}",
        side(&expr[..cmp])?,
        expr[cmp],
        side(&expr[cmp + 1..])?
    );
    if fix == original {
        return None;
    }
    let mut candidate = beam.to_string();
    candidate.replace_range(range, &fix);
    parse(&candidate).errors.is_empty().then_some(fix)
}

// @ref LLP 0046.040.002.000#review-revision — "validated"
// remains a legal name in ordinary expressions and assignments.
fn header_clause(t: &[&str]) -> bool {
    matches!(t.first(), Some(&("requires" | "ensures" | "facets" | "certify")))
        || matches!(t, ["validated", name, ..] if expressions::name(name))
}

fn lower_lines<'s>(input: impl IntoIterator<Item = Line<'s>>, mut out: String, map: &mut SourceMap) -> Result<Lowered> {
    let mut level = 0;
    let mut pending = false;
    let mut loop_clauses = None;
    let mut header = false;
    let mut public_fields = None;
    let mut record = false;
    let mut sum = None;
    let mut arm_depths = Vec::new();
    let mut extra_guards = Vec::new();
    let mut rows: Vec<_> = input.into_iter().filter(|row| !row.tokens.is_empty()).collect();
    let layouts = layout::extract(&mut rows)?;
    let choices = choices::Choices::collect(&rows)?;
    let mut next_row = 0;
    for (index, row) in rows.iter().enumerate() {
        if index < next_row {
            continue;
        }
        map.finish_row(out.len());
        let t = row.tokens.as_slice();
        let n = row.depth;
        let fail = |msg: &str| format!("K line {}: {msg}", row.number);
        if (pending && n != level + 1) || (!pending && n > level) {
            return Err(fail(
                "expected a single indent after a block opener and no other increase",
            ));
        }
        // @ref LLP 0041#invariants-on-dynamic-loops — only a consecutive
        // prefix belongs to a loop. Never emit a clause as a call.
        if t[0] == "invariant" && !record && sum.is_none() && loop_clauses != Some(n) {
            return Err(fail("place invariants at the start of a loop body"));
        }
        if t[0] != "invariant" {
            loop_clauses = None;
        }
        if pending {
            level += 1;
            pending = false
        }
        while level > n {
            if header {
                return Err(fail("function requires an executable body"));
            }
            level -= 1;
            out.push_str("}\n");
            while extra_guards.last() == Some(&level) {
                extra_guards.pop();
                out.push_str("}\n");
            }
        }
        while arm_depths.last().is_some_and(|d| *d > n) {
            arm_depths.pop();
        }
        let clause = header_clause(t);
        if header && n > 0 && !clause {
            out.push_str("{\n");
            header = false;
        }
        map.mark(out.len(), row);
        if n == 0 {
            if let ["from", file, "import", names @ ..] = t {
                // The project reader validated every name before expansion.
                let stem = imports::dependency(file)
                    .ok_or_else(|| fail("expected a sibling .lsrk file"))?;
                out.push_str(&format!("use {stem}.{{{}}}\n", names.concat()));
                continue;
            }
            record = false;
            public_fields = None;
            sum = None;
            // @ref LLP 0035.001#closed-outcomes — reuse Beam's nominal
            // sum and its exhaustiveness check. Declaration order assigns tags.
            if let ["sum", id, ":"] = t.strip_prefix(&["pub"]).unwrap_or(t) {
                if !expressions::name(id) {
                    return Err(fail("expected a sum name"));
                }
                if t[0] == "pub" {
                    out.push_str("pub ");
                }
                out.push_str(&format!("sum {id} {{\n"));
                sum = Some(*id);
                pending = true;
                continue;
            }
            if let [kind @ ("record" | "slab"), id, ":"] = t.strip_prefix(&["pub"]).unwrap_or(t) {
                if let Some(annotation) = &layouts[index] {
                    out.push_str(annotation);
                }
                if t[0] == "pub" {
                    if *kind != "record" {
                        return Err(fail("only records can be shared as public K data"));
                    }
                    public_fields = Some(std::collections::BTreeSet::new());
                    out.push_str("pub ");
                }
                if !expressions::name(id) {
                    return Err(fail("expected a record or slab name"));
                }
                out.push_str(&format!("{kind} {id} {{\n"));
                pending = true;
                record = true;
                continue;
            }
            // @ref LLP 0045.000.003#revision — leave physical rows in the
            // source map. Fixed-length escapes cannot cross chunk boundaries.
            if let ["const", id, ":", "Slice", "[", "u8", "]", "="] = t {
                if !expressions::name(id) {
                    return Err(fail("expected a byte table name"));
                }
                out.push_str(&format!("const {id}: Slice[u8] = b\""));
                next_row = index + 1;
                while let Some(chunk) = rows.get(next_row).filter(|r| r.depth > 0) {
                    match chunk.tokens.as_slice() {
                        [s] if chunk.depth == 1 && byte_literal(s) => {
                            out.push_str(&s[2..s.len()-1]);
                        }
                        _ => return Err(format!(
                            "K line {}: expected one indented byte string with valid escapes",
                            chunk.number
                        )),
                    }
                    next_row += 1;
                }
                if next_row == index + 1 {
                    return Err(fail("expected an indented byte string"));
                }
                out.push_str("\"\n");
                continue;
            }
            if let ["const", id, ":", "Slice", "[", "u8", "]", "=", literal] = t {
                if !expressions::name(id) || !byte_literal(literal) {
                    return Err(fail("expected a named Slice[u8] constant and a byte string with valid escapes"));
                }
                out.push_str(&format!("const {id}: Slice[u8] = {literal}\n"));
                continue;
            }
            if let ["const", id, ":", ty, "=", value @ ..] = t {
                if !expressions::name(id) || !expressions::name(ty) {
                    return Err(fail("expected a named, typed constant"));
                }
                let value = expr(value).map_err(|s| fail(&s))?;
                out.push_str(&format!("const {id}: {ty} = {value}\n"));
                continue;
            }
            if matches!(t, ["@", "view_method"]) {
                if !rows.get(index + 1).is_some_and(|r| {
                    r.depth == 0 && r.tokens.first() == Some(&"fn")
                }) {
                    return Err(fail("place @view_method directly above a private function"));
                }
                out.push_str("@view_method\n");
                continue;
            }
            if matches!(t, ["@", "export_abi"]) {
                out.push_str("@export_abi\n");
                continue;
            }
            let sig = signature(t).map_err(|s| fail(&s))?;
            out.push_str(&sig);
            out.push('\n');
            pending = true;
            header = true;
            continue;
        }
        if let Some(id) = sum {
            let variant = choices.variant(id, t[0]).map_err(|s| fail(&s))?;
            out.push_str(&variant);
            out.push('\n');
            continue;
        }
        if record {
            let [field, ":", ty @ ..] = t else {
                return Err(fail("expected a field name and type"));
            };
            if !expressions::name(field)
                || !(expressions::named_type(ty) || expressions::fixed_field_bytes(ty).is_some())
            {
                return Err(fail("expected one typed field per line"));
            }
            if let Some(fields) = &mut public_fields {
                // Named fields need the resolved graph, including imported children.
                if ty.len() != 1 || ty == ["usize"] {
                    return Err(fail(
                        "public record fields require a fixed-width integer, float, bool or shared record",
                    ));
                }
                if !fields.insert(*field) {
                    return Err(fail("duplicate public record field"));
                }
            }
            out.push_str(&format!("{field}: {}\n", ty.concat()));
            continue;
        }
        if clause {
            if !header || n != 1 {
                return Err(fail("contract clauses belong before the first statement"));
            }
            let args = &t[1..];
            if args.is_empty() || args[0] == ":" {
                return Err(fail("use a keyword followed by its clause"));
            }
            let value = if matches!(t[0], "facets" | "certify") {
                args.join(" ")
            } else {
                expr(args).map_err(|s| fail(&s))?
            };
            out.push_str(&format!("  {}: {value}\n", t[0]));
            continue;
        }
        let mut emit = Emitter::new(&mut out, row.number, extra_guards.len());
        pending = if arm_depths.last() == Some(&n) {
            emit.arm(t, &choices).map_err(|s| fail(&s))?
        } else if t[0] == "match" {
            arm_depths.push(n + 1);
            emit.match_header(t).map_err(|s| fail(&s))?
        } else {
            // An else belongs to the whole condition, even across comments.
            let has_else = t[0] == "if"
                && rows[index + 1..]
                    .iter()
                    .find(|next| next.depth <= n)
                    .is_some_and(|next| next.depth == n && next.tokens[0] == "else");
            let contracted = t[0] == "while"
                && rows
                    .get(index + 1)
                    .is_some_and(|next| next.depth == n + 1 && next.tokens[0] == "invariant");
            if groups::block_header(t)
                && rows
                    .get(index + 1)
                    .is_some_and(|next| next.depth == n + 1 && next.tokens[0] == "invariant")
            {
                return Err(fail("use an explicit range loop for a block invariant"));
            }
            let block = emit
                .statement(t, has_else, contracted)
                .map_err(|s| fail(&s))?;
            if block {
                if matches!(t[0], "for" | "while") {
                    loop_clauses = Some(n + 1);
                }
                extra_guards.extend(std::iter::repeat_n(n, emit.extra_blocks));
            }
            block
        };
    }
    map.finish_row(out.len());
    if pending || header {
        return Err("K: expected a nonempty function or block".into());
    }
    for _ in 0..level + extra_guards.len() {
        out.push_str("}\n")
    }
    let parsed = parse(&out);
    if let Some(e) = parsed.errors.first() {
        // @ref LLP 0034.002#checking-mixed-programs — an import and the
        // generated Beam preamble have different lengths.
        if let Some(origin) = map.origin(e.span) {
            let mut message = format!("K line {}: [{}] {}", origin.line, e.code, e.message);
            if e.code == "LSR0010"
                && let Some(row) = rows.iter().find(|row| row.number == origin.line)
                && let Some(fix) = shift_grouping(row, &out, e.span)
            {
                message.push_str(&format!(". Write `{fix}`"));
            }
            return Err(message);
        }
        return Err(format!("K: invalid lowered Beam [{}] {}", e.code, e.message));
    }
    // @ref LLP 0041#module-graph-targets — a private schema is also a
    // complete input to check. Keep rejecting empty and import-only files.
    if parsed.ast.items.iter().all(|item| matches!(item, crate::Item::Use(_))) {
        return Err("K: expected a declaration or function".into());
    }
    Ok(Lowered { text: out, ast: parsed.ast })
}

fn operator(s: &str) -> bool {
    matches!(
        s,
        "=" | "+"
            | "-"
            | "*"
            | "/"
            | "%"
            | "+="
            | "-="
            | "=="
            | "!="
            | "<"
            | ">"
            | "<="
            | ">="
            | "<<"
            | ">>"
            | "&"
            | "|"
            | "^"
            | "+%"
            | "-%"
            | "*%"
    )
}
fn space(prev: &str, cur: &str, readable: bool) -> bool {
    if prev.is_empty()
        || matches!(cur, ")" | "]" | "," | ":" | "." | "..")
        || matches!(prev, "(" | "[" | "@" | "." | "..")
    {
        return false;
    }
    if cur == "[" {
        return prev == "let";
    }
    if cur == "(" {
        return matches!(
            prev,
            "if" | "while"
                | "return"
                | "not"
                | "and"
                | "or"
                | "in"
                | "requires"
                | "ensures"
                | "invariant"
        ) || readable && operator(prev);
    }
    if matches!(prev, ":" | "," | "->") || cur == "->" {
        return true;
    }
    if operator(prev) || operator(cur) {
        return readable;
    }
    true
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Layout {
    Compact,
    Spaces,
    Readable,
}

/// Keep comments and literal text. Reject a formatting change if re-lexing it
/// changes the program (e.g. two individual operators becoming a new token).
pub fn format(src: &str, layout: Layout) -> Result<String> {
    let readable = layout == Layout::Readable;
    let unit = if layout == Layout::Compact {
        "\t"
    } else {
        "  "
    };
    let lowered = |text: &str| {
        if has_native_import(text) {
            lower_native_module(text).map(|m| (m.beam, Vec::new()))
        } else {
            lower_with_asm(text)
        }
    };
    let checked = |s: &str| {
        if has_host(s) {
            native_host(s).map(|(m, ops)| {
                let signatures: Vec<_> = ops.into_iter().map(|(_, op)| op).collect();
                (m.beam, vec![], signatures)
            })
        } else {
            lowered(s).map(|(beam, variants)| (beam, variants, vec![]))
        }
    };
    let beam = checked(src)?;
    let mut out = String::new();
    for line in lines(src)? {
        out.push_str(&unit.repeat(line.depth));
        let mut prev = "";
        let mut range = false;
        for word in line.tokens {
            if !range && space(prev, word, readable) {
                out.push(' ')
            }
            out.push_str(word);
            range = prev == ".." && word == "<";
            prev = word;
        }
        // @ref LLP 0049.018.002#revision — preserve raw atoms and pin spelling.
        if let Some(text) = line.machine {
            out.push_str(&rows::format(text, readable)?);
        }
        if let Some(c) = line.comment {
            if !prev.is_empty() || line.machine.is_some() {
                out.push_str("  ")
            }
            out.push_str(c);
        }
        out.push('\n');
    }
    if checked(&out)? != beam {
        return Err("K: formatting would change the lowered program".into());
    }
    Ok(out)
}
