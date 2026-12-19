use super::Result;

// Delimiters have already been balanced by the layout reader.
pub(super) fn find(t: &[&str], options: &[&str]) -> Option<usize> {
    let mut depth = 0;
    for (i, w) in t.iter().enumerate() {
        if depth == 0 && options.contains(w) {
            return Some(i);
        }
        match *w {
            "(" | "[" => depth += 1,
            ")" | "]" => depth -= 1,
            _ => {}
        }
    }
    None
}
pub(super) fn parts<'a, 's>(mut t: &'a [&'s str], sep: &str) -> Vec<&'a [&'s str]> {
    let mut out = vec![];
    while let Some(i) = find(t, &[sep]) {
        out.push(&t[..i]);
        t = &t[i + 1..]
    }
    out.push(t);
    out
}
pub(super) fn close(t: &[&str]) -> Result<usize> {
    let mut n = 0;
    for (i, w) in t.iter().enumerate() {
        match *w {
            "(" | "[" => n += 1,
            ")" | "]" => n -= 1,
            _ => {}
        }
        if n == 0 {
            return Ok(i);
        }
    }
    Err("unclosed expression".into())
}
pub(super) fn name(s: &str) -> bool {
    s.as_bytes()
        .first()
        .is_some_and(|b| b.is_ascii_alphabetic() || *b == b'_')
        && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
}
pub(super) fn named_type(t: &[&str]) -> bool {
    match t {
        [id] => name(id),
        [outer, "[", inner @ .., "]"] => name(outer) && named_type(inner),
        _ => false,
    }
}

// @ref LLP 0043.013#per-instance — check declarations even without
// a local binding. Ordinary local arrays can also use named lengths.
pub(super) fn fixed_field_bytes(ty: &[&str]) -> Option<u32> {
    let ["FixedArray", "[", elem, ",", len, "]"] = ty else {
        return None;
    };
    let width = match *elem {
        "u8" => 1,
        "i32" | "u32" | "f32" => 4,
        "i64" | "u64" | "f64" => 8,
        _ => return None,
    };
    if !len.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    len.parse::<u32>()
        .ok()?
        .checked_mul(width)
        .filter(|n| *n > 0)
}

// Never fuse two identifiers into a reserved lowering symbol.
fn signature_type(t: &[&str]) -> Result<String> {
    if t.windows(2).any(|pair| name(pair[0]) && name(pair[1])) {
        return Err("unexpected identifier in type".into());
    }
    Ok(t.concat())
}

// @ref LLP 0043.025.006#static-selection — encode the declaration only.
// The K elaborator accepts this reserved marker only as a direct parameter.
fn operation_type(t: &[&str]) -> Result<String> {
    let end = 1 + close(&t[1..])?;
    let ["->", result] = &t[end + 1..] else {
        return Err("expected fn(inputs) -> scalar or record".into());
    };
    let scalar = |s: &str| matches!(s, "bool" | "u8" | "u32" | "u64" | "i32" | "i64" | "f32" | "f64");
    if !name(result) {
        return Err("an operation must return a fixed-width scalar or Copy record".into());
    }
    let mut fields = vec![result.to_string()];
    let inputs = &t[2..end];
    if !inputs.is_empty() {
        for input in parts(inputs, ",") {
            let (label, ty, edit) = match input {
                ["edit", key, ":", ty @ ..] if name(key) => (Some(key), ty, true),
                [key, ":", ty @ ..] if name(key) => (Some(key), ty, false),
                _ => (None, input, false),
            };
            match ty {
                [s] if !edit && name(s) => {}
                ["Slice", "[", s, "]"] if scalar(s) => {}
                _ => return Err("use a scalar, Copy record, Slice[T] or edit name: Slice[T] in fn inputs".into()),
            }
            let value = ty.concat();
            fields.push(match label {
                None => value,
                Some(key) if edit => format!("__kEdit[{key},{value}]"),
                Some(key) => format!("__kIn[{key},{value}]"),
            });
        }
    }
    Ok(format!("__kFn[{}]", fields.join(",")))
}

pub(super) struct Parameter<'a, 's> {
    pub name: &'s str,
    pub edit: bool,
    pub ty: &'a [&'s str],
}

/// A group shares its type. Each name carries its own mode, including
/// inside an owner method and when checking forward calls.
pub(super) fn parameters<'a, 's>(t: &'a [&'s str]) -> Result<Vec<Parameter<'a, 's>>> {
    let mut params = Vec::new();
    if t.is_empty() {
        return Ok(params);
    }
    let mut group = Vec::new();
    for field in parts(t, ",") {
        let colon = find(field, &[":"]);
        let (edit, id) = match &field[..colon.unwrap_or(field.len())] {
            [id] => (false, *id),
            ["edit", id] => (true, *id),
            _ => return Err("expected parameter or edit parameter".into()),
        };
        if !name(id) {
            return Err("invalid parameter name".into());
        }
        group.push((edit, id));
        if let Some(i) = colon {
            let ty = &field[i + 1..];
            if ty.is_empty() {
                return Err("missing parameter type".into());
            }
            for (edit, name) in group.drain(..) {
                params.push(Parameter { name, edit, ty });
            }
        }
    }
    if !group.is_empty() {
        return Err("missing type at end of parameter group".into());
    }
    Ok(params)
}

pub(super) fn signature(t: &[&str]) -> Result<String> {
    let (prefix, rest) = match t {
        ["pub", "fn", rest @ ..] => ("pub fn", rest),
        ["fn", rest @ ..] => ("fn", rest),
        _ => return Err("expected fn or pub fn".into()),
    };
    let [id, "(", .., ":"] = rest else {
        return Err("use fn name(parameters) -> type:".into());
    };
    let end = 1 + close(&rest[1..])?;
    if !name(id) || rest.get(end + 1) != Some(&"->") || end + 3 >= rest.len() {
        return Err("expected a function name and return type".into());
    }
    // @ref LLP 0043.043.000#explicit-root — mark the chosen formal.
    // The typed checker must still establish the origin of each return.
    let (result, root) = match &rest[end + 2..rest.len() - 1] {
        [ty @ .., "from", input] if matches!(ty, ["Slice", "[", _, "]"]) => (ty, Some(*input)),
        ty => (ty, None),
    };
    let inputs = parameters(&rest[2..end])?;
    if let Some(id) = root {
        let mut found = inputs.iter().filter(|p| p.name == id);
        if !found.next().is_some_and(|p| !p.edit && p.ty == result) || found.next().is_some() {
            return Err("from needs one matching read-only Slice parameter".into());
        }
    }
    let mut params = Vec::new();
    for p in inputs {
        let mode = if root == Some(p.name) { "project in" } else if p.edit { "inout" } else { "in" };
        let mutable = if p.edit && p.ty[0] == "Slice" {
            "Mut"
        } else {
            ""
        };
        let ty = if p.ty.starts_with(&["fn", "("]) {
            if p.edit {
                return Err("pass a function without edit".into());
            }
            operation_type(p.ty)?
        } else {
            signature_type(p.ty)?
        };
        params.push(format!("{mode} {}: {mutable}{ty}", p.name));
    }
    Ok(format!(
        "{prefix} {id}({}) -> {}",
        params.join(", "),
        signature_type(result)?
    ))
}

/// K uses Beam's same-name arguments (LLP 0011.000 §1.3). Expand
/// `x:` to `x: x` only in argument position. A signature like `fn f(x:)`
/// must still report a missing type.
fn expand_labels(t: &mut Vec<&str>) {
    if !t.windows(2).any(|w| matches!(w, [":", "," | ")"])) {
        return;
    }
    let mut out = Vec::with_capacity(t.len());
    for (i, &word) in t.iter().enumerate() {
        out.push(word);
        if word != ":" || !matches!(t.get(i + 1), Some(&"," | &")")) {
            continue;
        }
        match &t[..i] {
            [.., "(" | ",", id] | [.., "(" | ",", "edit", id] if name(id) => out.push(*id),
            _ => {}
        }
    }
    *t = out;
}

/// Ordinary Beam calls can infer inout. Require the K call site to show
/// the edit, just as owner methods and fixed loans already do.
pub(super) fn prepare_calls(rows: &mut [super::Line<'_>]) -> Result<()> {
    let signature = |t: &[&str]| matches!(t, ["fn", ..] | ["pub", "fn", ..]);
    let mut declaration = false;
    for row in rows.iter_mut() {
        if row.depth == 0 {
            declaration = matches!(row.tokens.as_slice(), ["sum", ..] | ["pub", "sum", ..]);
        }
        if !declaration && !signature(&row.tokens) {
            if row.depth > 0 {
                super::predicates::expand(&mut row.tokens, &mut row.notices)
                    .map_err(|e| format!("K line {}: {e}", row.number))?;
            }
            expand_labels(&mut row.tokens);
        }
    }
    let mut edits = std::collections::BTreeMap::new();
    for row in rows.iter().filter(|r| r.depth == 0) {
        let t = row.tokens.as_slice();
        let ["fn", id, rest @ ..] = t.strip_prefix(&["pub"]).unwrap_or(t) else {
            continue;
        };
        if rest.first() != Some(&"(") {
            continue;
        }
        let end = close(rest)?;
        if !rest[1..end].contains(&"edit") {
            continue;
        }
        let params: Vec<_> = parameters(&rest[1..end])
            .map_err(|s| format!("K line {}: {s}", row.number))?
            .into_iter()
            .enumerate()
            .filter_map(|(i, p)| p.edit.then_some((i, p.name)))
            .collect();
        if !params.is_empty() {
            edits.insert(*id, params);
        }
    }
    let mut in_sum = false;
    for row in rows.iter() {
        let t = &row.tokens;
        if row.depth == 0 {
            in_sum = matches!(t.as_slice(), ["sum", ..] | ["pub", "sum", ..]);
        }
        if in_sum || signature(t) {
            continue;
        }
        for (i, pair) in t.windows(2).enumerate() {
            if pair[1] != "(" || (i > 0 && t[i - 1] == ".") {
                continue;
            }
            if i == 3 && super::groups::block_header(t) {
                continue;
            }
            let Some(params) = edits.get(pair[0]) else {
                continue;
            };
            let end = i + 1 + close(&t[i + 1..])?;
            let args = parts(&t[i + 2..end], ",");
            for &(pos, label) in params {
                if let Some(arg) = args.get(pos)
                    && !arg.is_empty()
                    && !matches!(*arg, ["edit", key, ":", _, ..] if name(key))
                {
                    return Err(format!(
                        "K line {}: {} mutates {label}. Use `edit {label}:` at the call",
                        row.number, pair[0]
                    ));
                }
            }
        }
    }
    Ok(())
}

fn argument(t: &[&str]) -> Result<String> {
    if let Some(i) = find(t, &[":"]) {
        let arg = match &t[..i] {
            [key] => key.to_string(),
            ["edit", key] => format!("inout {key}"),
            _ => return Err("expected name: value or edit name: value".into()),
        };
        return Ok(format!("{arg}: {}", expr(&t[i + 1..])?));
    }
    expr(t)
}

/// Parenthesize comparison operands and word operators explicitly for Beam.
pub(super) fn expr(t: &[&str]) -> Result<String> {
    if t.is_empty() {
        return Err("missing expression".into());
    }
    for (word, symbol) in [("or", " || "), ("and", " && ")] {
        if find(t, &[word]).is_some() {
            let items = parts(t, word)
                .into_iter()
                .map(|x| expr(x).map(|v| format!("({v})")))
                .collect::<Result<Vec<_>>>()?;
            return Ok(format!("({})", items.join(symbol)));
        }
    }
    if t[0] == "not" {
        let count = t.iter().take_while(|s| **s == "not").count();
        return Ok(format!("{}({})", "!".repeat(count), expr(&t[count..])?));
    }
    let cmp = ["==", "!=", "<", "<=", ">", ">="];
    if let Some(i) = find(t, &cmp) {
        if find(&t[i + 1..], &cmp).is_some() {
            return Err("chained comparisons need and".into());
        }
        return Ok(format!(
            "({} {} {})",
            expr(&t[..i])?,
            t[i],
            expr(&t[i + 1..])?
        ));
    }
    let mut out = vec![];
    let mut i = 0;
    while i < t.len() {
        let w = t[i];
        match w {
            "(" | "[" => {
                let j = i + close(&t[i..])?;
                let inner = &t[i + 1..j];
                if w == "[" {
                    if i == 0 || !name(t[i - 1]) {
                        return Err("index a named slice".into());
                    }
                    out.push(format!(".at({})", expr(inner)?));
                } else if i > 0 && name(t[i - 1]) {
                    let args = if inner.is_empty() {
                        vec![]
                    } else {
                        parts(inner, ",")
                            .into_iter()
                            .map(argument)
                            .collect::<Result<Vec<_>>>()?
                    };
                    out.push(format!("({})", args.join(", ")));
                } else {
                    out.push(format!("({})", expr(inner)?));
                }
                i = j;
            }
            "=" | ":=" | "&&" | "||" | ":" | "," => {
                return Err(format!("unexpected {w} in expression"));
            }
            _ => out.push(w.to_string()),
        }
        i += 1;
    }
    Ok(out.join(" "))
}
