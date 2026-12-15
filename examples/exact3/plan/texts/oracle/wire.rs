use exact_plan::Plan;

pub fn word(v: &mut Vec<u8>, x: usize) {
    v.extend(u32::try_from(x).unwrap().to_le_bytes())
}
pub fn bytes(v: &mut Vec<u8>, x: &[u8]) {
    word(v, x.len());
    v.extend(x)
}
pub fn string(v: &mut Vec<u8>, x: &str) {
    bytes(v, x.as_bytes())
}
pub fn input(s: &str) -> Vec<u8> {
    let mut v = vec![];
    string(&mut v, s);
    v
}

pub fn tables(p: &Plan) -> Vec<u8> {
    let mut v = vec![];
    word(&mut v, p.locales.len());
    for l in &p.locales {
        string(&mut v, p.str(l.name));
        string(&mut v, p.str(l.format));
        word(&mut v, l.texts.len as usize);
        for i in l.texts.iter() {
            let t = &p.texts[i.0 as usize];
            string(&mut v, p.str(t.key));
            string(&mut v, p.str(t.text));
        }
    }
    v
}
pub fn validation(p: &Plan) -> Vec<u8> {
    let mut v = tables(p);
    for o in [p.locale, p.format] {
        if let Some(id) = o {
            let s = p.slot(id);
            word(&mut v, id.0 as usize);
            v.extend([
                p.type_(s.ty).kind as u8,
                s.owner.is_some() as u8,
                s.late as u8,
                s.persist as u8,
            ]);
        } else {
            v.extend([255; 8])
        }
    }
    v
}
pub const BAD: [(&str, &str); 5] = [
    ("header", "locale"),
    ("locales", "name"),
    ("header", "format"),
    ("locales", "format"),
    ("locales", "texts"),
];

use exact_plan::i18n::{CompiledMessage, MatchKey};
use std::collections::{BTreeMap, BTreeSet};

pub fn compiled(c: &CompiledMessage) -> Vec<u8> {
    let mut v = Vec::new();
    match c {
        CompiledMessage::Simple(s) => {
            v.push(1);
            string(&mut v, s)
        }
        CompiledMessage::Match {
            selector,
            numeric_plural,
            variants,
        } => {
            v.push(2);
            string(&mut v, selector);
            v.push(*numeric_plural as u8);
            word(&mut v, variants.len());
            for arm in variants {
                match &arm.key {
                    MatchKey::Exact(k) => {
                        v.push(0);
                        string(&mut v, k)
                    }
                    MatchKey::Plural(c) => v.extend([1, *c as u8]),
                    MatchKey::Wildcard => v.push(2),
                }
                string(&mut v, &arm.pattern)
            }
        }
    }
    v
}
pub fn names<'a>(v: &mut Vec<u8>, s: impl ExactSizeIterator<Item = &'a String>) {
    word(v, s.len());
    for k in s {
        string(v, k)
    }
}
pub fn audit(
    base: &str,
    tables: &BTreeMap<String, BTreeMap<String, String>>,
    refs: &BTreeSet<String>,
    labels: &BTreeSet<String>,
) -> Vec<u8> {
    let mut x = input(base);
    word(&mut x, tables.len());
    for (tag, rows) in tables {
        string(&mut x, tag);
        string(&mut x, "");
        word(&mut x, rows.len());
        for (k, v) in rows {
            string(&mut x, k);
            string(&mut x, v)
        }
    }
    names(&mut x, refs.iter());
    names(&mut x, labels.iter());
    x
}

pub fn bindings(p: &Plan, known: &BTreeMap<String, Vec<String>>) -> Vec<u8> {
    let mut x = vec![];
    word(&mut x, known.len());
    for (name, fields) in known {
        string(&mut x, name);
        x.push(0);
        names(&mut x, fields.iter());
    }
    word(&mut x, p.surfaces.len());
    for row in &p.surfaces {
        string(&mut x, p.str(row.name));
        x.push(row.mode as u8);
        word(&mut x, row.args.len as usize);
        for id in row.args.iter() {
            string(&mut x, p.str(p.surface_arg(id).name))
        }
    }
    x
}
