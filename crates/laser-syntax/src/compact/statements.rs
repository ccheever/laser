use super::{
    Result,
    expressions::{close, expr, find, name, parts},
};

// FixedArray has a length argument, unlike the unary container types.
// Keep this local to bindings. Elaboration validates the scalar and length.
fn binding_type(ty: &[&str]) -> bool {
    match ty {
        ["FixedArray", "[", elem, ",", len, "]"] => {
            name(elem) && (name(len) || len.bytes().all(|c| c.is_ascii_digit()))
        }
        _ => super::expressions::named_type(ty),
    }
}

pub(super) struct Emitter<'a> {
    out: &'a mut String,
    tag: String,
    pub(super) extra_blocks: usize,
    remaining: usize,
}
impl<'a> Emitter<'a> {
    pub(super) fn new(out: &'a mut String, line: usize, outer_guards: usize) -> Self {
        Self {
            out,
            tag: format!("__k{line}_"),
            extra_blocks: 0,
            // A flat input must not create an arbitrarily deep Beam block.
            remaining: 32 - outer_guards,
        }
    }
    fn push(&mut self, s: &str) {
        self.out.push_str(s);
        self.out.push('\n')
    }

    pub(super) fn match_header(&mut self, t: &[&str]) -> Result<bool> {
        let ["match", value @ .., ":"] = t else {
            return Err("expected match value: followed by indented arms".into());
        };
        if value.is_empty() {
            return Err("expected a sum value after match".into());
        }
        let value = self.value(value)?;
        self.push(&format!("match {value} {{"));
        Ok(true)
    }

    pub(super) fn arm(
        &mut self,
        t: &[&str],
        choices: &super::choices::Choices<'_>,
    ) -> Result<bool> {
        let (ty, variant, fields, body) = match t {
            [ty, ".", variant, ":", body @ ..] => {
                (ty, variant, choices.pattern(ty, variant, None)?, body)
            }
            [ty, ".", variant, "(", ..] => {
                let end = 3 + close(&t[3..])?;
                let [":", body @ ..] = &t[end + 1..] else {
                    return Err("expected ':' after a match pattern".into());
                };
                (ty, variant, choices.pattern(ty, variant, Some(&t[4..end]))?, body)
            }
            _ => {
                return Err(
                    "handle each variant explicitly with Type.Variant: or Type.Variant(name):"
                        .into(),
                );
            }
        };
        if !name(ty) || !name(variant) {
            return Err("expected Type.Variant:".into());
        }
        self.push(&format!("{ty}.{variant}{fields} => {{"));
        self.block_body(body)
    }

    pub(super) fn statement(
        &mut self,
        t: &[&str],
        has_else: bool,
        contracted: bool,
    ) -> Result<bool> {
        if t.starts_with(&["let", "["]) {
            for line in super::groups::adjacent(t)? {
                self.push(&line);
            }
            return Ok(false);
        }
        if super::groups::block_header(t) {
            for line in super::groups::offsets(t, &self.tag)? {
                self.push(&line);
            }
            return Ok(true);
        }
        if !matches!(t[0], "if" | "else" | "while" | "for") {
            self.simple(t)?;
            return Ok(false);
        }
        let colon = find(t, &[":"]).ok_or("expected ':' after header")?;
        let head = &t[..colon];
        match head {
            ["else"] => self.push("else {"),
            ["if", cond @ ..] => {
                let cond = ungroup(cond)?;
                if !has_else {
                    let body = &t[colon + 1..];
                    if find(cond, &["or"]).is_some() {
                        // A small, unconditional exit leaves the false edge
                        // available to the next test and the following code.
                        if matches!(body, ["return"] | ["return", _] | ["continue"] | ["break"]) {
                            if let Some(terms) = guarded_terms(cond, "or", self.remaining, indexed)? {
                                for term in terms {
                                    self.guard(term, false)?;
                                    self.simple(body)?;
                                    self.push("}");
                                }
                                return Ok(false);
                            }
                        }
                    } else if let Some(terms) = guarded_terms(cond, "and", self.remaining, indexed)? {
                        self.extra_blocks = terms.len() - 1;
                        self.remaining -= self.extra_blocks;
                        for part in terms {
                            self.guard(part, false)?;
                        }
                        return self.block_body(body);
                    }
                }
                self.guard(cond, false)?;
            }
            ["while", cond @ ..] => {
                // Beam can lift reads ahead of a while. Put dynamic reads in
                // the loop body, including the right side of a short circuit.
                // A generated break before an invariant would turn the
                // clause into a statement. For these loops let Beam lower
                // the entire condition, including its short circuits.
                if !contracted && has_reads(cond) {
                    self.push("while true {");
                    for part in parts(cond, "and") {
                        if find(part, &["or"]).is_some() && find(cond, &["and"]).is_some() {
                            return Err(
                                "group mixed and/or expressions in indexed while conditions".into(),
                            );
                        }
                        let value = self.value(part)?;
                        self.push(&format!("if !({value}) {{ break }}"));
                    }
                } else {
                    self.push(&format!("while {} {{", expr(cond)?));
                }
            }
            ["for", id, "in", range @ ..] if name(id) => {
                let i = find(range, &[".."]).ok_or("expected lo..<hi")?;
                if range.get(i + 1) != Some(&"<") {
                    return Err("expected exclusive upper bound '..<'".into());
                }
                self.push(&format!(
                    "for {id} in {} .. {} {{",
                    expr(&range[..i])?,
                    expr(&range[i + 2..])?
                ));
            }
            _ => return Err("unsupported block header".into()),
        }
        self.block_body(&t[colon + 1..])
    }

    fn block_body(&mut self, body: &[&str]) -> Result<bool> {
        if body.is_empty() {
            return Ok(true);
        }
        if body[0] == "invariant" {
            return Err("place invariants at the start of an indented loop body".into());
        }
        self.simple(body)?;
        for _ in 0..=self.extra_blocks {
            self.push("}");
        }
        Ok(false)
    }

    // @ref LLP 0034.007#short-circuit-guards — keep the original test on
    // the branch containing the guarded load. Do not replay an operand.
    fn guard(&mut self, term: &[&str], negate: bool) -> Result<()> {
        let test = self.value(term)?;
        if negate {
            self.push(&format!("if !({test}) {{"));
        } else {
            self.push(&format!("if {test} {{"));
        }
        Ok(())
    }

    fn value(&mut self, t: &[&str]) -> Result<String> {
        let t = ungroup(t)?;
        // Only split an expression when a later operand could issue a load
        // before its guard. Ordinary scalar tests stay visible to the verifier.
        for op in ["or", "and"] {
            if let Some(i) = find(t, &[op]) {
                if has_reads(&t[i + 1..])
                    || (has_reads(&t[..i]) && t[..i].iter().any(|x| matches!(*x, "and" | "or")))
                {
                    let id = format!("{}cond{}", self.tag, self.out.len());
                    // @ref LLP 0043.031.002#correcting-a-displaced-proof — a
                    // byte guard ends with this value. Extending it over the
                    // body can take the last guard slot from a later index.
                    let read = if indexed(t) { indexed } else { byte_window };
                    if let Some(terms) = guarded_terms(t, op, self.remaining, read)? {
                        let guards = terms.len() - 1;
                        let is_or = op == "or";
                        self.remaining -= guards;
                        self.push(&format!("var {id}: bool = {is_or}"));
                        for term in &terms[..guards] {
                            self.guard(term, is_or)?;
                        }
                        let last = self.value(terms[guards])?;
                        self.push(&format!("{id} = {last}"));
                        for _ in 0..guards {
                            self.push("}");
                        }
                        self.remaining += guards;
                        return Ok(id);
                    }
                    // Other chains retain the bounded-depth sequential lowering.
                    let first = self.value(&t[..i])?;
                    self.push(&format!("var {id}: bool = {first}"));
                    for part in parts(&t[i + 1..], op) {
                        let neg = if op == "or" { "!" } else { "" };
                        self.push(&format!("if {neg}{id} {{"));
                        let next = self.value(part)?;
                        self.push(&format!("{id} = {next}\n}}"));
                    }
                    return Ok(id);
                }
                return expr(t);
            }
        }
        if t.first() == Some(&"not") && t.get(1) == Some(&"(") && close(&t[1..])? + 2 == t.len() {
            return Ok(format!("!({})", self.value(&t[2..t.len() - 1])?));
        }
        expr(t)
    }

    // @ref LLP 0043.030.000#evaluation — do not run a user call
    // between the row snapshot and the store, even underneath a guard.
    fn indexed_write(
        &mut self,
        root: &str,
        index: &[&str],
        path: &[&str],
        op: &str,
        rhs: &[&str],
    ) -> Result<()> {
        if !name(root) || op != "="
            || !path.chunks(2).all(|pair| matches!(pair, [".", field] if name(field)))
        {
            return Err("use rows[index].field = value".into());
        }
        for operand in [index, rhs] {
            if operand.windows(2).any(|w| {
                w[1] == "(" && name(w[0]) && !matches!(w[0], "and" | "or" | "not")
            })
            {
                return Err("bind calls before an indexed field assignment".into());
            }
        }
        let p = self.tag.clone();
        let key = expr(index)?;
        self.push(&format!("let {p}index: u32 = {key}"));
        self.push(&format!("var {p}item = {root}.at({p}index)"));
        let value = self.value(rhs)?;
        self.push(&format!("{p}item{} = {value}", path.concat()));
        self.push(&format!("{root}.set({p}index, {p}item)"));
        Ok(())
    }

    fn simple(&mut self, t: &[&str]) -> Result<()> {
        let line = match t {
            ["let" | "var", "[", ..] => {
                return Err("use an adjacent let binding on its own line".into());
            }
            ["return"] => "return".into(),
            ["return", rhs @ ..] => format!("return {}", self.value(rhs)?),
            ["invariant", rhs @ ..] => format!("invariant {}", expr(rhs)?),
            // @ref LLP 0043.005#revised-call-proposal — the entire statement
            // is a named call. Only resolution can decide whether it returns a value.
            [id, "(", .., ")"] if name(id) && close(&t[1..])? + 2 == t.len() => expr(t)?,
            ["break"] | ["continue"] => t[0].into(),
            [s, ".", op @ ("clear" | "pop"), "(", ")"] if name(s) => format!("{s}.{op}()"),
            [s, ".", "update", "(", .., ")"] if name(s) => expr(t)?,
            [s, ".", op @ ("copy" | "swap" | "fill"), "(", args @ .., ")"] if name(s) => {
                return self.operation(s, op, args);
            }
            _ => {
                let Some(i) = find(t, &["=", "+=", "-="]) else {
                    return Err("use an explicit return, binding or assignment".into());
                };
                let op = t[i];
                // @ref LLP 0043.030.000#revision — value() can emit guard
                // statements, so select the target before expanding the RHS.
                if let [s, "[", ..] = &t[..i] {
                    let end = 1 + close(&t[1..i])?;
                    if t.get(end + 1) == Some(&".") {
                        return self.indexed_write(s, &t[2..end], &t[end + 1..i], op, &t[i + 1..]);
                    }
                }
                let rhs = self.value(&t[i + 1..])?;
                match &t[..i] {
                    [s, ".", field, "[", idx @ .., "]"] if name(s) && name(field) && op == "=" => {
                        format!("{s}.{field}.set({}, {rhs})", expr(idx)?)
                    }
                    [s, "[", idx @ .., "]"] if name(s) => {
                        let index = expr(idx)?;
                        if op == "=" {
                            format!("{s}.set({index}, {rhs})")
                        } else {
                            let key = format!("{}index", self.tag);
                            self.push(&format!("let {key} = {index}"));
                            format!("{s}.set({key}, {s}.at({key}) {} ({rhs}))", &op[..1])
                        }
                    }
                    [kw @ ("let" | "var"), id] if name(id) && op == "=" => {
                        format!("{kw} {id} = {rhs}")
                    }
                    [kw @ ("let" | "var"), id, ":", ty @ ..]
                        if name(id) && binding_type(ty) && op == "=" =>
                    {
                        format!("{kw} {id}: {} = {rhs}", ty.concat())
                    }
                    [id, ".", field] if name(id) && name(field) => {
                        format!("{id}.{field} {op} {rhs}")
                    }
                    [id, path @ ..]
                        if name(id)
                            && op == "="
                            && path.len() >= 4
                            && path
                                .chunks(2)
                                .all(|pair| matches!(pair,[".",field] if name(field))) =>
                    {
                        format!("{id}{} = {rhs}", path.concat())
                    }
                    [id] if name(id) => format!("{id} {op} {rhs}"),
                    _ => return Err("invalid assignment target".into()),
                }
            }
        };
        self.push(&line);
        Ok(())
    }

    fn operation(&mut self, s: &str, op: &str, args: &[&str]) -> Result<()> {
        let fields = parts(args, ",");
        let n = if op == "swap" { 2 } else { 3 };
        if fields.len() != n {
            return Err(format!("{op} takes {n} arguments"));
        }
        let p = self.tag.clone();
        // Capture operands before any write so aliases and repeated indices
        // have the same meaning in both copy directions.
        for (key, arg) in ["a", "b", "c"].iter().zip(&fields) {
            self.push(&format!("let {p}{key} = {}", expr(arg)?));
        }
        match op {
            "swap" => self.push(&format!(
                "let {p}v = {s}.at({p}a)
{s}.set({p}a, {s}.at({p}b))
{s}.set({p}b, {p}v)"
            )),
            "fill" => self.push(&format!(
                "for {p}i in {p}a .. {p}b {{
{s}.set({p}i, {p}c)
}}"
            )),
            "copy" => {
                // Preserve the existing bounds proof for adjacent shifts.
                // The original checked operands above still evaluate even
                // for an empty range. Only scalar identifiers are reused.
                match fields.as_slice() {
                    [[a], [x, "+", "1"], [b, "-", y]] if a == x && a == y && name(a) && name(b) => {
                        self.push(&format!(
                            "var {p}i = {a}
while {p}i < {b} {{
{s}.set({p}i, {s}.at({p}i + 1))
{p}i = {p}i + 1
}}"
                        ))
                    }
                    [[b, "+", "1"], [x], [a, "-", y]] if b == x && b == y && name(a) && name(b) => {
                        self.push(&format!(
                            "var {p}i = {a}
while {p}i > {b} {{
invariant {p}i <= {a}
{s}.set({p}i, {s}.at({p}i - 1))
{p}i = {p}i - 1
}}"
                        ))
                    }
                    _ => self.push(&format!(
                        "if {p}a <= {p}b {{
for {p}i in 0 .. {p}c {{
{s}.set({p}a + {p}i, {s}.at({p}b + {p}i))
}}
}} else {{
var {p}r = {p}c
while {p}r > 0 {{
{p}r = {p}r - 1
{s}.set({p}a + {p}r, {s}.at({p}b + {p}r))
}}
}}"
                    )),
                }
            }
            _ => unreachable!(),
        }
        Ok(())
    }
}
fn ungroup<'a>(mut t: &'a [&'a str]) -> Result<&'a [&'a str]> {
    while t.first() == Some(&"(") && close(t)? + 1 == t.len() {
        t = &t[1..t.len() - 1];
    }
    Ok(t)
}

fn indexed(t: &[&str]) -> bool {
    t.contains(&"[") || t.windows(3).any(|w| w == [".", "at", "("])
}

fn byte_window(t: &[&str]) -> bool {
    t.windows(3).any(|w| w == [".", "eq_at", "("])
}

// Flatten only the same connective. In particular, keep a parenthesized
// disjunction intact when it is a single operand of an "and".
fn guarded_terms<'a>(
    t: &'a [&'a str],
    op: &str,
    remaining: usize,
    read: fn(&[&str]) -> bool,
) -> Result<Option<Vec<&'a [&'a str]>>> {
    fn collect<'a>(t: &'a [&'a str], op: &str, terms: &mut Vec<&'a [&'a str]>) -> Result<()> {
        let t = ungroup(t)?;
        if (op == "and" && find(t, &["or"]).is_some()) || find(t, &[op]).is_none() {
            terms.push(t);
        } else {
            for term in parts(t, op) {
                collect(term, op, terms)?;
            }
        }
        Ok(())
    }
    if remaining == 0 || !read(t) || find(t, &[op]).is_none() {
        return Ok(None);
    }
    let mut terms = Vec::new();
    collect(t, op, &mut terms)?;
    if terms.len() > remaining + 1 {
        return Ok(None);
    }
    // Only change lowering if an earlier scalar test can guard a later
    // indexed access. Keep unrelated owner calls and read pairs untouched.
    let mut scalar = false;
    for term in &terms {
        if scalar && read(term) {
            return Ok(Some(terms));
        }
        scalar |= !has_reads(term);
    }
    Ok(None)
}

fn has_reads(t: &[&str]) -> bool {
    t.contains(&"[")
        || t.windows(2)
            .any(|w| name(w[0]) && !matches!(w[0], "not" | "and" | "or") && w[1] == "(")
}
