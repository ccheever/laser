//! Rust representation of the K strings interface.
use crate::{Plan, PlanError};
pub(crate) mod wasm;
pub(crate) mod wire;
use wire::*;

pub(crate) fn call(op: u32, data: &[u8]) -> Vec<u8> {
    let mut out = vec![0; 64];
    loop {
        let n = plan_k::plan_texts_call(op, data, &mut out).unwrap();
        assert_ne!(n, u32::MAX, "K text job refused input or capacity");
        if n as usize <= out.len() {
            out.truncate(n as usize);
            return out;
        }
        out.resize(n as usize, 0);
    }
}
pub(crate) fn text(v: Vec<u8>) -> String {
    String::from_utf8(v).unwrap()
}
pub(crate) fn number(b: &[u8]) -> usize {
    u32::from_le_bytes(b[..4].try_into().unwrap()) as usize
}
/// Validate one message.
pub fn validate_message(s: &str) -> Result<(), String> {
    let v = call(2, &input(s));
    if v.is_empty() {
        Ok(())
    } else {
        Err(text(v))
    }
}
/// Names point into the caller's text.
pub fn placeholders(s: &str) -> impl Iterator<Item = &str> {
    let v = call(3, &input(s));
    (0..v.len()).step_by(8).map(move |i| {
        let a = number(&v[i..]);
        &s[a..a + number(&v[i + 4..])]
    })
}
/// Interpolate with one host callback per request.
pub fn fill<'v>(s: &str, value: impl Fn(&str) -> Option<&'v str>, limit: usize) -> Option<String> {
    let mut x = input(s);
    x.extend((limit as u64).to_le_bytes());
    let mut state = [0, limit as u64, 0, 0, 0];
    let mut pending: Option<&str> = None;
    loop {
        let reply = pending.map_or(u64::MAX, |v| v.len() as u64);
        let tag = plan_k::plan_texts_next(s.as_bytes(), reply, &mut state).unwrap();
        if tag == 0 {
            return None;
        }
        // Never copy a replacement that K has refused for exceeding the limit.
        if let Some(v) = pending {
            string(&mut x, v);
        }
        match tag {
            1 => break,
            2 => {
                let start = state[3] as usize;
                let name = &s[start..start + state[4] as usize];
                pending = value(name);
                x.push(pending.is_some() as u8);
            }
            _ => unreachable!(),
        }
    }
    // K computed the exact output size. Materialize once with all replies.
    let mut out = vec![0; 1 + (limit - state[1] as usize)];
    let n = plan_k::plan_texts_call(4, &x, &mut out).unwrap();
    assert_eq!(n as usize, out.len());
    assert_eq!(out.remove(0), 1);
    Some(text(out))
}
fn cycle(c: u8) -> Option<&'static str> {
    match c {
        12 => Some("h12"),
        23 => Some("h23"),
        0 => None,
        _ => unreachable!(),
    }
}
/// Unicode extension lookup.
pub fn hour_cycle(s: &str) -> Option<&str> {
    cycle(plan_k::plan_hour_cycle(s.as_bytes()).unwrap() as u8)
}
/// Locale and optional explicit hour cycle.
pub fn format_tag(a: &str, b: &str) -> String {
    let mut x = input(a);
    string(&mut x, b);
    text(call(5, &x))
}
impl Plan {
    /// Resolve the requested table.
    pub fn resolve_locale(&self, s: &str) -> Option<&str> {
        let mut x = tables(self);
        string(&mut x, s);
        self.locales
            .get(number(&call(7, &x)))
            .map(|l| self.str(l.name))
    }
    /// Lookup including base fallback.
    pub fn localized(&self, s: &str, key: &str) -> Option<&str> {
        let mut x = tables(self);
        string(&mut x, s);
        string(&mut x, key);
        let n = number(&call(8, &x));
        self.locales
            .iter()
            .flat_map(|l| l.texts.iter())
            .nth(n)
            .map(|i| self.str(self.texts[i.0 as usize].text))
    }
    /// Format metadata.
    pub fn format_data<'a>(&'a self, s: &'a str) -> Option<(&'a str, Option<&'a str>)> {
        let mut x = tables(self);
        string(&mut x, s);
        let v = call(9, &x);
        self.locales
            .get(number(&v))
            .map(|l| (self.str(l.format), cycle(v[4])))
    }
    pub(crate) fn validate_texts(&self) -> Result<(), PlanError> {
        let v = call(6, &validation(self));
        if v.is_empty() {
            return Ok(());
        }
        let (table, field) = BAD[v[0] as usize - 1];
        Err(PlanError::BadReference {
            table,
            row: u32::from_le_bytes(v[1..5].try_into().unwrap()),
            field,
        })
    }
}
// Expression byte limit mirrored from PLAN_MAX_STRING.
// MAX_STRING
