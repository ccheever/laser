//! The product scanner and binding comparison run in K.
use crate::{
    i18n::Response,
    strings::{call, text, wire::*},
    Plan,
};
use std::collections::BTreeMap;

// CONST_AND_VIEW

impl Undeclared {
    /// Borrow the slot selected by K without copying either string.
    pub fn surface(&self) -> &str {
        let (tag, slots) = match self {
            Self::Name { surface, argument } => (1, [argument.as_str(), surface.as_str()]),
            Self::Arity { surface, .. } => (0, [surface.as_str(), ""]),
        };
        slots[call(22, &[tag])[0] as usize]
    }
}

/// Parse packed product records.
pub fn declared(bytes: &[u8]) -> Result<BTreeMap<String, Vec<String>>, String> {
    let v = call(20, bytes);
    let mut r = Response(&v);
    if r.tag() == 0 {
        return Err(text(r.0.to_vec()));
    }
    let mut map = BTreeMap::new();
    while !r.0.is_empty() {
        map.insert(r.string(), r.names());
    }
    Ok(map)
}
/// Ordered findings returned by the K binding check.
pub fn undeclared(p: &Plan, known: &BTreeMap<String, Vec<String>>) -> Vec<Undeclared> {
    let v = call(21, &bindings(p, known));
    let mut r = Response(&v);
    let mut issues = vec![];
    while !r.0.is_empty() {
        let surface = r.string();
        issues.push(match r.tag() {
            0 => Undeclared::Arity {
                surface,
                passed: r.len(),
            },
            1 => Undeclared::Name {
                surface,
                argument: r.string(),
            },
            _ => unreachable!(),
        })
    }
    issues
}
