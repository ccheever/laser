//! @ref LLP 0043.035.001#revision — resolve named patterns before
//! lowering them to the positional Beam representation.
use super::expressions::{name, parameters, parts};
use super::{Line, Result};
use std::collections::{BTreeMap, BTreeSet};

type Fields<'a> = Vec<(&'a str, &'a str)>;

pub(super) struct Choices<'a> {
    variants: BTreeMap<(&'a str, &'a str), Fields<'a>>,
}

impl<'a> Choices<'a> {
    pub fn collect(rows: &'a [Line<'a>]) -> Result<Self> {
        let mut variants = BTreeMap::new();
        let mut sum = None;
        let mut declared = BTreeSet::new();
        for row in rows {
            let t = row.tokens.as_slice();
            if row.depth == 0 {
                sum = match t.strip_prefix(&["pub"]).unwrap_or(t) {
                    ["sum", id, ":"] => {
                        if !declared.insert(*id) {
                            return Err(format!("K line {}: duplicate sum {id}", row.number));
                        }
                        Some(*id)
                    }
                    _ => None,
                };
            } else if row.depth == 1
                && let Some(id) = sum
            {
                let fields = declaration(t).map_err(|e| format!("K line {}: {e}", row.number))?;
                let key = (id, t[0]);
                if variants.insert(key, fields).is_some() {
                    return Err(format!(
                        "K line {}: duplicate variant {id}.{}",
                        row.number, t[0]
                    ));
                }
            }
        }
        Ok(Self { variants })
    }

    pub fn variant(&self, ty: &str, case: &str) -> Result<String> {
        let fields = self
            .variants
            .get(&(ty, case))
            .ok_or("expected a variant name")?;
        if fields.is_empty() {
            return Ok(case.to_owned());
        }
        let members: Vec<_> = fields
            .iter()
            .map(|(key, ty)| format!("{key}: {ty}"))
            .collect();
        Ok(format!("{case}({})", members.join(", ")))
    }

    pub fn pattern(&self, ty: &str, case: &str, args: Option<&[&str]>) -> Result<String> {
        let Some(fields) = self.variants.get(&(ty, case)).filter(|v| v.len() > 1) else {
            let Some(t) = args else {
                return Ok(String::new());
            };
            return match t {
                [id] if name(id) && *id != "_" => Ok(format!("({id})")),
                _ => Err("bind one payload explicitly with Type.Variant(name):".into()),
            };
        };
        let Some(t) = args else {
            return Err(format!("label every binding of {ty}.{case}"));
        };
        let mut pending: BTreeMap<_, _> = fields
            .iter()
            .enumerate()
            .map(|(i, (key, _))| (*key, i))
            .collect();
        let mut names = BTreeSet::new();
        let mut bindings = vec![""; fields.len()];
        for item in parts(t, ",") {
            let [label, ":", id] = item else {
                return Err(format!("label every binding of {ty}.{case}"));
            };
            let Some(slot) = pending.remove(label) else {
                return Err(format!("unknown or repeated field {label} of {ty}.{case}"));
            };
            if !name(id) || *id == "_" || !names.insert(*id) {
                return Err("use a distinct local name for each payload field".into());
            }
            bindings[slot] = id;
        }
        if let Some((missing, _)) = pending.first_key_value() {
            return Err(format!("missing field {missing} of {ty}.{case}"));
        }
        Ok(format!("({})", bindings.join(", ")))
    }
}

fn declaration<'a>(t: &'a [&'a str]) -> Result<Fields<'a>> {
    if !name(t[0]) || t[0] == "_" {
        return Err("expected a variant name".into());
    }
    if t.len() == 1 {
        return Ok(Vec::new());
    }
    let [_, "(", args @ .., ")"] = t else {
        return Err("expected a variant name or typed payload fields".into());
    };
    if args.is_empty() {
        return Err("omit parentheses on a fieldless variant".into());
    }
    let mut keys = BTreeSet::new();
    let mut fields = Vec::new();
    for param in parameters(args)? {
        if param.edit || param.name == "_" || !keys.insert(param.name) {
            return Err("use distinct named payload fields without edit".into());
        }
        // @ref LLP 0043.035.000#revision — widths have the same meaning
        // when a scalar is bound in a pattern and in ordinary code.
        let [ty @ ("u8" | "u32" | "i32" | "u64" | "i64" | "bool")] = param.ty else {
            return Err("expected a fixed-width integer or bool payload".into());
        };
        fields.push((param.name, *ty));
    }
    Ok(fields)
}
