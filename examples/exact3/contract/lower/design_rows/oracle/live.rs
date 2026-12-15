// The reference tests run serially. Capture distinct projections after
// the call so neither the legacy seeds nor the work counts are affected.
use contract_syntax::{Attr, Expr};
use serde_json::{Value, json};
use std::io::Write;

pub(crate) fn emit(value: Value) {
    let current = std::thread::current();
    let test = current.name().unwrap_or_default();
    if !(test.starts_with("theme::rows::tests::") || test.starts_with("theme::inherit::tests::")) {
        return;
    }
    let mut f = std::fs::OpenOptions::new()
        .append(true)
        .create(true)
        .open(std::env::var("DESIGN_LIVE").unwrap())
        .unwrap();
    writeln!(f, "{test}\t{value}").unwrap();
}

pub(crate) fn read(dials: &[(String, exact_forma::Kind)], attr: &Attr, answer: bool) {
    let ids: Vec<_> = crate::tags::rows(attr).iter().map(|r| *r as u8).collect();
    let mut data = String::new();
    let mut words = vec![];
    let mut steps = [0u64; 3];
    let literal = match &attr.value {
        Expr::Str(s, _) => Some(s.as_str()),
        _ => None,
    };
    for (name, k) in dials {
        words.extend([data.len(), name.len(), *k as usize]);
        data += name;
    }
    if let Some(name) = literal {
        let found = dials.iter().position(|(n, _)| n == name);
        steps = [
            found.map_or(dials.len(), |i| i + 1) as u64,
            found.is_some() as _,
            found.is_none() as _,
        ];
    }
    emit(
        json!(["theme_inherit",[data,words,literal.is_some(),literal.unwrap_or(""),ids],
        {"work":steps,"ret":answer as u32}]),
    );
}
