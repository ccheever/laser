//! A K owner is a set of private locals with one receiver. Expand each call
//! with all its fields together, before ordinary Beam elaboration.
//! @ref LLP 0014#11-explicit-typedir-droplocal-compositional-linearity--self-contained-cancellation-consumers — keep each container a normal affine local.
use super::{
    Line, Result,
    expressions::{close, find, fixed_field_bytes, name, named_type, parameters, parts},
};
use std::collections::{BTreeMap, BTreeSet};

struct Field<'s> {
    number: usize,
    name: &'s str,
    ty: &'s [&'s str],
    init: &'s [&'s str],
    session: bool,
}

struct Argument<'s> {
    name: &'s str,
    value_type: Option<&'s str>,
    edit: bool,
}

struct Method<'s> {
    params: Vec<Argument<'s>>,
    ret: &'s str,
}

struct Owner<'s> {
    tag: String,
    fields: Vec<Field<'s>>,
    methods: BTreeMap<&'s str, Method<'s>>,
    records: BTreeSet<&'s str>,
}

// Own the synthesized names until the normal layout pass finishes. Keep the
// original line numbers, including after a declaration expands into N locals.
struct Expanded {
    declaration: Option<usize>,
    number: usize,
    depth: usize,
    words: Vec<String>,
}

impl Expanded {
    fn borrowed(&self) -> Line<'_> {
        Line {
            notices: vec![],
            declaration: self.declaration,
            number: self.number,
            depth: self.depth,
            tokens: self.words.iter().map(String::as_str).collect(),
            machine: None,
            comment: None,
        }
    }
}

fn error(row: &Line<'_>, msg: &str) -> String {
    format!("K line {}: {msg}", row.number)
}

fn words(t: &[&str]) -> Vec<String> {
    t.iter().map(|s| s.to_string()).collect()
}

fn method_args<'a>(t: &'a [&'a str]) -> Result<Vec<Argument<'a>>> {
    parameters(t)?
        .into_iter()
        .map(|p| {
            let value_type = match p.ty {
                [ty] if !p.edit && name(ty) => Some(*ty),
                ["Slice", "[", elem, "]"] if name(elem) => None,
                _ => return Err("owner methods take named values, slices or edit slices".into()),
            };
            Ok(Argument {
                name: p.name,
                value_type,
                edit: p.edit,
            })
        })
        .collect()
}

impl<'s> Owner<'s> {
    fn parse(rows: &[&'s Line<'s>]) -> Result<Self> {
        // The native host experiment calls the private methods from the same
        // translation unit. Moving a comment must not rename those methods.
        // A length prefix keeps names containing underscores unambiguous.
        let id = rows[0].tokens[1];
        let mut def = Self {
            tag: format!("__ko{}_{id}_", id.len()),
            fields: vec![],
            methods: BTreeMap::new(),
            records: BTreeSet::new(),
        };
        let mut array_bytes = 0u32;
        let mut record = false;
        for row in &rows[1..] {
            let t = row.tokens.as_slice();
            if row.depth > 1 {
                if record {
                    let [field, ":", ty @ ..] = t else {
                        return Err(error(row, "expected a private record field"));
                    };
                    if row.depth != 2 || !name(field) || !named_type(ty) {
                        return Err(error(row, "invalid private record field"));
                    }
                } else if def.methods.is_empty() {
                    return Err(error(row, "unexpected indent in owner"));
                }
                continue;
            }
            record = false;
            match t {
                ["record", id, ":"] if name(id) && def.methods.is_empty() => {
                    if !def.records.insert(id) {
                        return Err(error(row, "duplicate private record"));
                    }
                    record = true;
                }
                ["fn", id, "(", args @ .., ")", "->", ty, ":"] if name(id) && name(ty) => {
                    let keys = method_args(args).map_err(|m| error(row, &m))?;
                    if keys
                        .iter()
                        .any(|arg| def.fields.iter().any(|f| f.name == arg.name))
                        || def
                            .methods
                            .insert(
                                id,
                                Method {
                                    params: keys,
                                    ret: ty,
                                },
                            )
                            .is_some()
                    {
                        return Err(error(
                            row,
                            "duplicate method or parameter hides owner state",
                        ));
                    }
                }
                ["fn", _, "(", .., ")", "->", "Slice", "[", _, "]", ":"] => {
                    return Err(error(row, "a borrowed slice cannot escape an owner method"));
                }
                _ if def.methods.is_empty() => {
                    let (session, t) = match t {
                        ["session", rest @ ..] => (true, rest),
                        _ => (false, t),
                    };
                    let [id, ":", tail @ ..] = t else {
                        return Err(error(row, "expected an initialized owner field"));
                    };
                    let i = find(tail, &["="])
                        .ok_or_else(|| error(row, "missing field initializer"))?;
                    let (ty, init) = (&tail[..i], &tail[i + 1..]);
                    if ty.first() == Some(&"FixedArray") {
                        let size = fixed_field_bytes(ty).ok_or_else(|| {
                            error(row, "owner arrays require numeric elements and a positive decimal length")
                        })?;
                        if session || init != ["fixed_new", "(", ")"] {
                            return Err(error(
                                row,
                                "owner arrays require per-instance fixed_new()",
                            ));
                        }
                        array_bytes = array_bytes
                            .checked_add(size)
                            .filter(|n| *n <= 4096)
                            .ok_or_else(|| error(row, "owner arrays exceed 4096 bytes in total"))?;
                    } else if !named_type(ty) {
                        return Err(error(row, "invalid or duplicate owner field"));
                    }
                    if !name(id)
                        || init.is_empty()
                        || def.fields.iter().any(|f| f.name == *id)
                    {
                        return Err(error(row, "invalid or duplicate owner field"));
                    }
                    // A session counter has no dependency on a particular instance.
                    if session
                        && (!matches!(ty, ["u32" | "u64"])
                            || init.len() != 1
                            || init[0].parse::<u64>().is_err()
                            || (ty == ["u32"] && init[0].parse::<u32>().is_err()))
                    {
                        return Err(error(row, "session fields require a literal u32 or u64"));
                    }
                    def.fields.push(Field {
                        number: row.number,
                        name: id,
                        ty,
                        init,
                        session,
                    });
                }
                _ => {
                    return Err(error(
                        row,
                        "declare fields and private records before methods",
                    ));
                }
            }
        }
        if def.fields.iter().all(|f| f.session) || def.methods.is_empty() {
            return Err(error(
                rows[0],
                "an owner needs instance storage and a method",
            ));
        }
        Ok(def)
    }

    // A nested record is copyable. Its type and constructor
    // are local to the declaration. Callers can only infer and relay the value.
    fn internal(&self, t: &[&str]) -> Vec<String> {
        t.iter()
            .map(|s| {
                if self.records.contains(s) {
                    format!("{}type_{s}", self.tag)
                } else {
                    s.to_string()
                }
            })
            .collect()
    }

    fn implementation(&self, row: &Line<'_>) -> Result<Expanded> {
        let t = row.tokens.as_slice();
        let mut output = self.internal(t);
        if row.depth == 1 && t[0] == "fn" {
            output[1] = format!("{}call_{}", self.tag, t[1]);
            let mut hidden = vec![];
            for field in &self.fields {
                hidden.extend(words(&["edit", field.name, ":"]));
                hidden.extend(self.internal(field.ty));
                hidden.push(",".into());
            }
            if t[3] == ")" {
                hidden.pop();
            }
            output.splice(3..3, hidden);
        }
        Ok(Expanded {
            declaration: None,
            number: row.number,
            depth: row.depth - 1,
            words: output,
        })
    }
}

struct Instance<'a> {
    def: &'a Owner<'a>,
    tag: String,
}

impl Instance<'_> {
    fn local(&self, field: &Field<'_>) -> String {
        let tag = if field.session {
            &self.def.tag
        } else {
            &self.tag
        };
        format!("{tag}state_{}", field.name)
    }

    fn declare(&self, row: &Line<'_>, first: bool, out: &mut Vec<Expanded>) -> Result<()> {
        for (i, field) in self.def.fields.iter().enumerate() {
            if field.session && !first {
                continue;
            }
            let mut decl = vec!["var".into(), self.local(field), ":".into()];
            decl.extend(self.def.internal(field.ty));
            decl.push("=".into());
            let mut init = self.def.internal(field.init);
            for (j, &word) in field.init.iter().enumerate() {
                // Initializers may refer to prior fields, never the calling scope.
                if !name(word)
                    || matches!(word, "true" | "false")
                    || (j > 0 && field.init[j - 1] == ".")
                    || field.init.get(j + 1) == Some(&":")
                    || field.init.get(j + 1) == Some(&"(")
                {
                    continue;
                }
                let Some(prior) = self.def.fields[..i].iter().find(|f| f.name == word) else {
                    return Err(error(row, "owner initializer references a non-field"));
                };
                init[j] = self.local(prior);
            }
            decl.extend(init);
            out.push(Expanded {
                declaration: Some(field.number),
                number: row.number,
                depth: 1,
                words: decl,
            });
        }
        Ok(())
    }

    // The generic Beam host-call fallback can infer a requested return type.
    // Keep private values in a closed set of named locals here instead.
    fn call(
        &self,
        t: &[&str],
        scope: &Scope<'_>,
        out: &mut Vec<String>,
    ) -> Result<(usize, Option<String>)> {
        let [_, ".", method, "(", ..] = t else {
            return Err(format!(
                "{} is an opaque owner. Use a method on the whole owner",
                t[0]
            ));
        };
        let Some(sig) = self.def.methods.get(method) else {
            return Err(format!("unknown owner method {method}"));
        };
        let end = 3 + close(&t[3..])?;
        let args = if end == 4 {
            vec![]
        } else {
            parts(&t[4..end], ",")
        };
        if args.len() != sig.params.len()
            || args.iter().zip(&sig.params).any(|(part, arg)| match *part {
                ["edit", k, ":", _, ..] => !arg.edit || *k != arg.name,
                [k, ":", _, ..] => arg.edit || *k != arg.name,
                _ => true,
            })
        {
            let keys = sig
                .params
                .iter()
                .map(|p| {
                    if p.edit {
                        format!("edit {}", p.name)
                    } else {
                        p.name.to_string()
                    }
                })
                .collect::<Vec<_>>()
                .join(", ");
            return Err(format!("expected {method}({keys}) with named values only"));
        }
        out.push(format!("{}call_{method}", self.def.tag));
        out.push("(".into());
        for field in &self.def.fields {
            out.extend(words(&["edit", field.name, ":"]));
            out.push(self.local(field));
            out.push(",".into());
        }
        for (arg, param) in args.iter().zip(&sig.params) {
            let (key, rhs) = arg.split_at(if param.edit { 3 } else { 2 });
            out.extend(words(key));
            if let Some(ty) = param.value_type.filter(|ty| self.def.records.contains(ty)) {
                let value = match rhs {
                    [id] => scope.values.get(id),
                    _ => None,
                };
                let kind = format!("{}type_{ty}", self.def.tag);
                let Some(value) = value.filter(|v| v.kind == kind) else {
                    return Err(format!("{method} needs a {ty} issued by this owner type"));
                };
                out.push(value.local.clone());
            } else {
                if rhs
                    .iter()
                    .any(|id| scope.locals.contains_key(id) || scope.values.contains_key(id))
                {
                    return Err(
                        "bind nested owner calls separately and pass only public values here"
                            .into(),
                    );
                }
                out.extend(words(rhs));
            }
            out.push(",".into());
        }
        out.pop();
        out.push(")".into());
        let kind = self
            .def
            .records
            .contains(sig.ret)
            .then(|| format!("{}type_{}", self.def.tag, sig.ret));
        Ok((end + 1, kind))
    }
}

struct Opaque {
    kind: String,
    local: String,
    depth: usize,
}

#[derive(Default)]
struct Scope<'s> {
    locals: BTreeMap<&'s str, Instance<'s>>,
    values: BTreeMap<&'s str, Opaque>,
    initialized: BTreeSet<&'s str>,
}

impl<'s> Scope<'s> {
    fn bind(
        &mut self,
        row: &'s Line<'s>,
        prefix: &[&'s str],
        kind: String,
        rhs: Vec<String>,
    ) -> Result<Vec<String>> {
        let mut out = match prefix {
            [kw @ ("let" | "var"), id, "="]
                if name(id) && !self.locals.contains_key(id) && !self.values.contains_key(id) =>
            {
                let local = format!("__kv{}", row.number);
                self.values.insert(
                    id,
                    Opaque {
                        local: local.clone(),
                        kind,
                        depth: row.depth,
                    },
                );
                vec![kw.to_string(), local, "=".into()]
            }
            [id, "="] if self.values.get(id).is_some_and(|v| v.kind == kind) => {
                vec![self.values[id].local.clone(), "=".into()]
            }
            _ => {
                return Err(
                    "bind an opaque result on a separate line or copy it to the same opaque type"
                        .into(),
                );
            }
        };
        out.extend(rhs);
        Ok(out)
    }

    fn rewrite(&mut self, row: &'s Line<'s>) -> Result<Vec<String>> {
        let t = row.tokens.as_slice();
        self.values.retain(|_, v| v.depth <= row.depth);
        let mut out = vec![];
        let mut i = 0;
        while i < t.len() {
            let word = t[i];
            // Named arguments and selectors do not refer to local bindings.
            if (t.get(i + 1) == Some(&":") && i > 0 && matches!(t[i - 1], "(" | ","))
                || (i > 0 && t[i - 1] == ".")
            {
                out.push(word.to_string());
                i += 1;
                continue;
            }
            if let Some(instance) = self.locals.get(word) {
                let mut call = vec![];
                let (n, kind) = instance.call(&t[i..], self, &mut call)?;
                if let Some(kind) = kind {
                    if i + n != t.len() {
                        return Err("opaque results must be bound directly".into());
                    }
                    return self.bind(row, &t[..i], kind, call);
                }
                out.extend(call);
                i += n;
                continue;
            }
            if let Some(value) = self.values.get(word) {
                if i + 1 == t.len() {
                    return self.bind(row, &t[..i], value.kind.clone(), vec![value.local.clone()]);
                }
                if i != 0 || t.get(1) != Some(&"=") {
                    return Err(
                        "opaque values can only be copied or passed to a matching owner method"
                            .into(),
                    );
                }
            }
            out.push(word.to_string());
            i += 1;
        }
        if self.values.contains_key(t[0]) {
            return Err("cannot overwrite an opaque value with a public expression".into());
        }
        Ok(out)
    }
}

/// Only the names and session lifetimes survive K expansion. Types, layout,
/// admission and drops must come from elaborating the returned Beam program.
#[derive(Debug)]
pub struct HostOwner {
    pub tag: String,
    pub fields: Vec<(String, Option<u64>)>,
    pub methods: Vec<String>,
    pub records: Vec<String>,
    /// @ref LLP 0043.032.000#result-boundary — only source declarations,
    /// before synthesizing private types for any owner in the file.
    pub local_records: BTreeSet<String>,
}

pub fn host_owner(src: &str, id: &str) -> Result<(String, HostOwner)> {
    let (beam, host) = expand(
        &super::expand_chains(super::program_lines(src)?)?,
        Some(id),
        &mut super::SourceMap::default(),
    )?;
    Ok((beam.text, host.ok_or_else(|| format!("unknown K owner {id}"))?))
}

// @ref LLP 0043.016#one-checked-entry — keep the selected constructor
// and the imports in the very same translation.
pub fn native_owner(src: &str, id: &str) -> Result<(super::NativeModule, HostOwner)> {
    let rows = super::imports::native_rows(src)?;
    let mut map = super::SourceMap::new(src, &rows);
    let (beam, host) = expand(&super::expand_chains(rows)?, Some(id), &mut map)?;
    let owner = host.ok_or_else(|| format!("unknown K owner {id}"))?;
    Ok((super::NativeModule { beam: beam.text, ast: beam.ast, map }, owner))
}

pub(super) fn lower(input: &[Line<'_>], map: &mut super::SourceMap) -> Result<super::Lowered> {
    Ok(expand(input, None, map)?.0)
}

fn expand(
    input: &[Line<'_>],
    selected: Option<&str>,
    map: &mut super::SourceMap,
) -> Result<(super::Lowered, Option<HostOwner>)> {
    let mut host = None;
    let rows = input
        .iter()
        .filter(|row| !row.tokens.is_empty())
        .collect::<Vec<_>>();
    let mut defs = BTreeMap::new();
    let mut out = vec![];
    let shadows_fixed_new = rows.iter().any(|row| {
        row.depth == 0
            && matches!(
                row.tokens.as_slice(),
                ["pub", "fn" | "record", "fixed_new", ..] | ["fn" | "record", "fixed_new", ..]
            )
    });
    // @ref LLP 0043.012#scope — expansion would otherwise hide owner state
    // among ordinary private locals before elaboration. Include later sums.
    let mut payloads = BTreeSet::new();
    let mut fixed_records = BTreeSet::new();
    let mut record = None;
    let mut sum = None;
    for row in &rows {
        if row.depth == 0 {
            record = match row.tokens.as_slice() {
                ["record", id, ":"] => Some(*id),
                _ => None,
            };
            sum = match row.tokens.as_slice() {
                ["sum", id, ":"] => Some(*id),
                _ => None,
            };
        } else if let Some(id) = sum
            && row.tokens.len() > 1
        {
            payloads.insert(id);
        } else if let Some(id) = record
            && matches!(row.tokens.as_slice(), [_, ":", "FixedArray", ..])
        {
            fixed_records.insert(id);
        }
    }
    let mut rest = rows.as_slice();
    while let Some(row) = rest.first() {
        let n = rest[1..]
            .iter()
            .position(|r| r.depth == 0)
            .map_or(rest.len(), |i| i + 1);
        let (block, tail) = rest.split_at(n);
        rest = tail;
        if row.tokens[0] == "owner" {
            let ["owner", id, ":"] = row.tokens.as_slice() else {
                return Err(error(row, "expected owner Name:"));
            };
            if row.depth != 0
                || !name(id)
                || defs.contains_key(id)
                || out
                    .last()
                    .is_some_and(|r: &Expanded| r.words.first().is_some_and(|s| s == "@"))
            {
                return Err(error(
                    row,
                    "expected a unique top-level owner without an ABI export",
                ));
            }
            let def = Owner::parse(block)?;
            for field in &def.fields {
                if let ["FixedArray", "[", elem, ..] = field.ty
                    && (shadows_fixed_new
                        || def.records.contains("fixed_new")
                        || def.records.contains("FixedArray")
                        || def.records.contains(elem))
                {
                    return Err(error(row, "owner array type or fixed_new is shadowed"));
                }
                if matches!(field.ty,
                    [ty] | ["Arena" | "Pool" | "Handle", "[", ty, "]"]
                        if fixed_records.contains(ty)
                ) {
                    return Err(error(
                        row,
                        "a record with fixed arrays cannot be owner state",
                    ));
                }
                if matches!(field.ty, [ty] if payloads.contains(ty)) {
                    return Err(format!(
                        "K line {}: private payloads cannot be owner state",
                        field.number
                    ));
                }
            }
            for line in &block[1..] {
                if line.depth == 1 && !matches!(line.tokens[0], "fn" | "record") {
                    continue;
                }
                out.push(def.implementation(line)?);
            }
            if selected == Some(*id) {
                // Generate an ordinary, private initializer from exactly the same
                // declarations as a local instance, even for owners with no client.
                let tag = def.tag.clone();
                out.push(Expanded {
                    declaration: None,
                    number: row.number,
                    depth: 0,
                    words: words(&[
                        "fn",
                        &format!("{tag}construct"),
                        "(",
                        ")",
                        "->",
                        "bool",
                        ":",
                    ]),
                });
                Instance {
                    def: &def,
                    tag: tag.clone(),
                }
                .declare(row, true, &mut out)?;
                out.push(Expanded {
                    declaration: None,
                    number: row.number,
                    depth: 1,
                    words: words(&["return", "true"]),
                });
                host = Some(HostOwner {
                    tag,
                    fields: def
                        .fields
                        .iter()
                        .map(|f| {
                            (
                                f.name.to_owned(),
                                f.session
                                    .then(|| f.init[0].parse().expect("checked session literal")),
                            )
                        })
                        .collect(),
                    methods: def.methods.keys().map(|id| id.to_string()).collect(),
                    records: def.records.iter().map(|id| id.to_string()).collect(),
                    local_records: rows.iter().filter(|r| r.depth == 0)
                        .filter_map(|r| match r.tokens.as_slice() {
                            ["record", id, ":"] | ["pub", "record", id, ":"] => Some(id.to_string()),
                            _ => None,
                        })
                        .collect(),
                });
            }
            defs.insert(*id, def);
        } else {
            client(block, &defs, &mut out)?;
        }
    }
    Ok((
        super::lower_lines(out.iter().map(Expanded::borrowed), String::new(), map)?,
        host,
    ))
}

fn client<'s>(
    rows: &[&'s Line<'s>],
    defs: &'s BTreeMap<&str, Owner<'s>>,
    out: &mut Vec<Expanded>,
) -> Result<()> {
    let mut scope = Scope::default();
    let is_fn = matches!(rows[0].tokens.as_slice(), ["fn", ..] | ["pub", "fn", ..]);
    for row in rows {
        let t = row.tokens.as_slice();
        if let ["var", id, ":", ty, "=", ctor, "(", ")"] = t
            && let Some(def) = defs.get(ty)
        {
            if !is_fn
                || row.depth != 1
                || ty != ctor
                || !name(id)
                || scope.locals.contains_key(id)
                || scope.values.contains_key(id)
            {
                return Err(error(row, "initialize a fresh owner at function scope"));
            }
            let instance = Instance {
                def,
                tag: format!("__ki{}_", row.number),
            };
            instance.declare(row, scope.initialized.insert(*ty), out)?;
            scope.locals.insert(id, instance);
            continue;
        }
        for (i, pair) in t.windows(2).enumerate() {
            if pair[1] == "("
                && (i == 0 || t[i - 1] != ".")
                && (defs.contains_key(pair[0])
                    || defs
                        .values()
                        .any(|d| d.records.contains(pair[0]) || d.methods.contains_key(pair[0])))
            {
                return Err(error(
                    row,
                    "private constructor or method requires an owner receiver",
                ));
            }
        }
        let words = scope.rewrite(row).map_err(|m| error(row, &m))?;
        out.push(Expanded {
            declaration: None,
            number: row.number,
            depth: row.depth,
            words,
        });
    }
    Ok(())
}
