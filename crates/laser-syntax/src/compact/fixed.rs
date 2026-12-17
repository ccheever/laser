//! Lexical FixedArena[u32] and FixedArena[u8]. Erase a checked loan to a writable slice and a
//! private cursor. Both backends execute the same ordinary checked operations.
//! @ref LLP 0034.000#smallest-design — the representation has no grow or drop path.
use super::{
    Line, Result,
    expressions::{close, name, parts},
};
use std::collections::BTreeMap;

const PUSH: &str = "fn $op(inout slots: MutSlice[$elem], inout count: u32, in value: $elem) -> bool
  facets: no_gc
  certify: no_alloc
{
  if count >= slots.len { return false }
  slots.set(count, value)
  count = count + 1
  return true
}
";
const AT: &str = "fn $op(inout slots: MutSlice[$elem], in count: u32, in index: u32) -> $elem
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
    elem: Element,
}

// @ref LLP 0044.001#storage — a byte store changes only the value type.
// Keep cursor arithmetic in u32 and use the original u32 helper names.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Element {
    Word,
    Byte,
}

impl Element {
    fn parse(ty: &str) -> Option<Self> {
        match ty {
            "u32" => Some(Self::Word),
            "u8" => Some(Self::Byte),
            _ => None,
        }
    }
    fn spelling(self) -> &'static str {
        match self {
            Self::Word => "u32",
            Self::Byte => "u8",
        }
    }
    fn push(self) -> &'static str {
        match self {
            Self::Word => "__kfa_push",
            Self::Byte => "__kfa_push_u8",
        }
    }
    fn at(self) -> &'static str {
        match self {
            Self::Word => "__kfa_at",
            Self::Byte => "__kfa_at_u8",
        }
    }
}

#[derive(Default)]
struct Used {
    push: bool,
    at: bool,
}

#[derive(Default)]
pub(super) struct Operations(BTreeMap<Element, Used>);

impl Operations {
    pub fn emit(&self, beam: &mut String) {
        for (&elem, used) in &self.0 {
            for (enabled, source, op) in [(used.push, PUSH, elem.push()), (used.at, AT, elem.at())]
            {
                if enabled {
                    beam.push_str(&source.replace("$op", op).replace("$elem", elem.spelling()));
                }
            }
        }
    }
}

fn helper<'s>(t: &[&'s str]) -> Option<(&'s str, &'s str, Element)> {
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
            ty,
            "]",
            "," | ")",
            ..,
        ] if name(id) && name(f) && !t[10..].contains(&"FixedArena") => {
            Some((f, id, Element::parse(ty)?))
        }
        _ => None,
    }
}

fn backing_param(header: &[&str], id: &str) -> Option<Element> {
    let header = header.strip_prefix(&["pub"]).unwrap_or(header);
    let ["fn", _, "(", ..] = header else {
        return None;
    };
    let end = close(&header[2..]).ok()?;
    parts(&header[3..2 + end], ",")
        .iter()
        .find_map(|part| match *part {
            ["edit", arg, ":", "Slice", "[", elem, "]"] if *arg == id => Element::parse(elem),
            _ => None,
        })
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
        if let Some((f, id, elem)) = helper(&row.tokens) {
            helpers.insert(f, (id, elem));
        }
    }
    let mut header = Vec::new();
    let mut loan: Option<Loan<'s>> = None;
    let mut used = std::collections::BTreeSet::new();
    let mut in_header = false;
    let mut declared = false;
    let mut export = false;
    for row in rows {
        let fail = |why: &str| format!("K line {}: {why}", row.number);
        let t = &row.tokens[..];
        if t.is_empty() {
            continue;
        }
        if row.depth == 0 {
            in_header = true;
            header = row.tokens.clone();
            used.clear();
            loan = None;
            declared = false;
            if let Some((_, id, elem)) = helper(t) {
                if export {
                    return Err(fail("a FixedArena helper must be private"));
                }
                loan = Some(Loan {
                    id,
                    backing: SLOTS,
                    elem,
                    depth: 1,
                });
                declared = true;
                row.tokens.splice(
                    3..10,
                    [
                        "edit",
                        SLOTS,
                        ":",
                        "Slice",
                        "[",
                        elem.spelling(),
                        "]",
                        ",",
                        "edit",
                        COUNT,
                        ":",
                        "u32",
                    ],
                );
            } else if t.contains(&"FixedArena") {
                return Err(fail(
                    "use edit name: FixedArena[u32] or FixedArena[u8] as the first parameter of a private function",
                ));
            }
            export = matches!(header.as_slice(), ["@", "export_abi"]);
            continue;
        }
        in_header &= row.depth == 1 && super::header_clause(t);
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
            _,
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
            let Some(elem) = backing_param(&header, storage).filter(|_| !used.contains(storage))
            else {
                return Err(fail(
                    "fixed_arena needs an unused edit Slice[u32] or Slice[u8] parameter",
                ));
            };
            if t[2] == ":" && t[5] != elem.spelling() {
                return Err(fail(
                    "FixedArena annotation must match its backing element type",
                ));
            }
            declared = true;
            loan = Some(Loan {
                id,
                backing: storage,
                elem,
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
        if !in_header {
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
            if let Some(&(formal, elem)) = helpers.get(key) {
                if t.get(i + 1) != Some(&"(") {
                    continue;
                }
                let Some(l) = &loan else {
                    return Err(fail("helper requires an active FixedArena loan"));
                };
                if l.elem != elem {
                    return Err(fail("FixedArena helper and backing element types differ"));
                }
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
                if helpers.get(f) == Some(&(*key, l.elem)) && *actual == l.id {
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
                        ops.0.entry(l.elem).or_default().push = true;
                        out.extend([
                            l.elem.push(),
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
                        ops.0.entry(l.elem).or_default().at = true;
                        out.extend([
                            l.elem.at(),
                            "(",
                            "edit",
                            "slots",
                            ":",
                            l.backing,
                            ",",
                            "count",
                            ":",
                            COUNT,
                            ",",
                            "index",
                            ":",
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
