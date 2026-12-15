//! Lexical FixedArena[u32]. Erase a checked loan to a writable slice and a
//! private cursor. Both backends execute the same ordinary checked operations.
//! @ref LLP 0034.000#smallest-design — the representation has no grow or drop path.
use super::{
    Line, Result,
    expressions::{close, name, parts},
};
use std::collections::BTreeMap;

const PUSH: &str =
    "fn __kfa_push(inout slots: MutSlice[u32], inout count: u32, in value: u32) -> bool
  facets: no_gc
  certify: no_alloc
{
  if count >= slots.len { return false }
  slots.set(count, value)
  count = count + 1
  return true
}
";
const AT: &str = "fn __kfa_at(inout slots: MutSlice[u32], in count: u32, in index: u32) -> u32
  facets: no_gc
  certify: no_alloc
{
  let live = slots.take(count)
  return live.at(index)
}
";

const COUNT: &str = "__kfa_n";
const SLOTS: &str = "__kfa_s";

struct Loan<'a> {
    id: &'a str,
    backing: &'a str,
    depth: usize,
}

#[derive(Default)]
pub(super) struct Operations {
    push: bool,
    at: bool,
}

impl Operations {
    pub fn emit(&self, beam: &mut String) {
        if self.push {
            beam.push_str(PUSH);
        }
        if self.at {
            beam.push_str(AT);
        }
    }
}

fn helper<'s>(t: &[&'s str]) -> Option<(&'s str, &'s str)> {
    match t {
        [
            "fn",
            f,
            "(",
            "edit",
            id,
            ":",
            "FixedArena",
            "[",
            "u32",
            "]",
            "," | ")",
            ..,
        ] if name(id) && name(f) && !t[10..].contains(&"FixedArena") => Some((f, id)),
        _ => None,
    }
}

fn backing_param(header: &[&str], id: &str) -> bool {
    let (["fn", _, "(", ..] | ["pub", "fn", _, "(", ..]) = header else {
        return false;
    };
    let start = if header[0] == "pub" { 3 } else { 2 };
    let Ok(end) = close(&header[start..]) else {
        return false;
    };
    parts(&header[start + 1..start + end], ",")
        .iter()
        .any(|p| *p == ["edit", id, ":", "Slice", "[", "u32", "]"])
}

// Keep edit operations out of short-circuit and repeated conditions until
// evaluation order is represented directly by the compact expression reader.
fn single_call(prefix: &[&str], rest: &[&str]) -> bool {
    match prefix {
        ["return"] | ["let" | "var", _, "="] | ["let" | "var", _, ":", _, "="] => rest.is_empty(),
        ["if"] | ["if", "not"] => rest.first() == Some(&":"),
        _ => false,
    }
}

pub(super) fn expand<'s>(rows: &mut [Line<'s>]) -> Result<Operations> {
    let mut ops = Operations::default();
    if !rows.iter().any(|r| {
        r.tokens
            .iter()
            .any(|w| matches!(*w, "fixed_arena" | "FixedArena"))
    }) {
        return Ok(ops);
    }
    let mut helpers = BTreeMap::new();
    for row in rows.iter().filter(|r| r.depth == 0) {
        if let Some((f, id)) = helper(&row.tokens) {
            helpers.insert(f, id);
        }
    }
    let mut header = Vec::new();
    let mut loan: Option<Loan<'s>> = None;
    let mut used = std::collections::BTreeSet::new();
    let mut declared = false;
    let mut export = false;
    for row in rows {
        let fail = |why: &str| format!("K line {}: {why}", row.number);
        let t = &row.tokens[..];
        if t.is_empty() {
            continue;
        }
        if row.depth == 0 {
            header = row.tokens.clone();
            used.clear();
            loan = None;
            declared = false;
            if let Some((_, id)) = helper(t) {
                if export {
                    return Err(fail("a FixedArena helper must be private"));
                }
                loan = Some(Loan {
                    id,
                    backing: SLOTS,
                    depth: 1,
                });
                declared = true;
                row.tokens.splice(
                    3..10,
                    [
                        "edit", SLOTS, ":", "Slice", "[", "u32", "]", ",", "edit", COUNT, ":",
                        "u32",
                    ],
                );
            } else if t.contains(&"FixedArena") {
                return Err(fail(
                    "use edit name: FixedArena[u32] as the first parameter of a private function",
                ));
            }
            export = matches!(header.as_slice(), ["@", "export_abi"]);
            continue;
        }
        if loan.as_ref().is_some_and(|l| row.depth < l.depth) {
            loan = None;
        }
        if let ["var", id, "=", storage, ".", "fixed_arena", "(", ")"]
        | [
            "var",
            id,
            ":",
            "FixedArena",
            "[",
            "u32",
            "]",
            "=",
            storage,
            ".",
            "fixed_arena",
            "(",
            ")",
        ] = t
        {
            if declared || !name(id) || id == storage || header.contains(id) || used.contains(id) {
                return Err(fail("use one fresh FixedArena binding per function"));
            }
            if !backing_param(&header, storage) || used.contains(storage) {
                return Err(fail(
                    "fixed_arena needs an unused edit Slice[u32] parameter",
                ));
            }
            declared = true;
            loan = Some(Loan {
                id,
                backing: storage,
                depth: row.depth,
            });
            row.tokens = vec!["var", COUNT, ":", "u32", "=", "0"];
            continue;
        }
        if t.contains(&"FixedArena") || t.contains(&"fixed_arena") {
            return Err(fail(
                "use var queue=slots.fixed_arena() with lexical backing",
            ));
        }
        if !matches!(t[0], "requires" | "ensures" | "certify" | "facets") {
            // Reading a capacity cannot create an alias. Be conservative
            // about all other earlier uses, including derived views.
            for (i, word) in t.iter().enumerate() {
                if t.get(i + 1..i + 3) != Some(&[".", "len"][..]) {
                    used.insert(*word);
                }
            }
        }
        // A lowered helper has two ordinary parameters. Check every source
        // call here so no caller can manufacture that pair or bypass edit.
        for (i, key) in t.iter().enumerate() {
            if let Some(&formal) = helpers.get(key) {
                if t.get(i + 1) != Some(&"(") {
                    continue;
                }
                let Some(l) = &loan else {
                    return Err(fail("helper requires an active FixedArena loan"));
                };
                if t.get(i + 2..i + 6) != Some(&["edit", formal, ":", l.id][..])
                    || !matches!(t.get(i + 6), Some(&"," | &")"))
                    || !single_call(&t[..i], &t[i + 2 + close(&t[i + 1..])?..])
                {
                    return Err(fail(
                        "pass the fixed arena once as the first named edit argument",
                    ));
                }
            }
        }
        let Some(l) = &loan else { continue };
        if t.contains(&l.backing) {
            return Err(fail(
                "backing slice is exclusively borrowed by FixedArena until dedent",
            ));
        }
        if t == [l.id, ".", "clear", "(", ")"] {
            row.tokens = vec![COUNT, "=", "0"];
            continue;
        }
        let mut out = Vec::with_capacity(t.len());
        let mut i = 0;
        while i < t.len() {
            if let [f, "(", "edit", key, ":", actual, ..] = &t[i..] {
                if helpers.get(f) == Some(key) && *actual == l.id {
                    out.extend([
                        *f, "(", "edit", SLOTS, ":", l.backing, ",", "edit", COUNT, ":", COUNT,
                    ]);
                    i += 6;
                    continue;
                }
            }
            if t[i] != l.id {
                out.push(t[i]);
                i += 1;
                continue;
            }
            match &t[i + 1..] {
                [".", "len", ..] => {
                    // Always an rvalue, even as the argument to another call.
                    out.extend(["(", COUNT, "+%", "0", ")"]);
                    i += 3;
                }
                [".", "push" | "at", "(", ..] | ["[", ..] => {
                    let open = if t[i + 1] == "[" { i + 1 } else { i + 3 };
                    let end = open + close(&t[open..])?;
                    let arg = &t[open + 1..end];
                    if arg.is_empty() || parts(arg, ",").len() != 1 || arg.contains(&l.id) {
                        return Err(fail("evaluate the fixed arena argument separately"));
                    }
                    if t[i + 1] == "." && t[i + 2] == "push" {
                        if !single_call(&t[..i], &t[end + 1..]) {
                            return Err(fail(
                                "bind the push result or use it directly in if or return",
                            ));
                        }
                        ops.push = true;
                        out.extend([
                            "__kfa_push",
                            "(",
                            "edit",
                            "slots",
                            ":",
                            l.backing,
                            ",",
                            "edit",
                            "count",
                            ":",
                            COUNT,
                            ",",
                            "value",
                            ":",
                        ]);
                    } else {
                        ops.at = true;
                        out.extend([
                            "__kfa_at", "(", "edit", "slots", ":", l.backing, ",", "count", ":",
                            COUNT, ",", "index", ":",
                        ]);
                    }
                    out.extend_from_slice(arg);
                    out.push(")");
                    i = end + 1;
                }
                _ => {
                    return Err(fail(
                        "FixedArena cannot escape, move or be used as growable storage",
                    ));
                }
            }
        }
        row.tokens = out;
    }
    Ok(ops)
}
