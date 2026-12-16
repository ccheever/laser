// Representation conversions at the generated ABI boundary.
use crate::*;
use std::collections::{BTreeMap, BTreeSet};
include!("fixes.rs");

pub fn text(v: &mut Vec<u8>, s: &str) {
    v.extend((s.len() as u64).to_le_bytes());
    v.extend(s.as_bytes());
}
fn map(v: &mut Vec<u8>, m: &BTreeMap<String, String>) {
    v.extend((m.len() as u64).to_le_bytes());
    for (k, b) in m {
        text(v, k);
        text(v, b);
    }
}
pub fn wire(w: &Wire) -> Vec<u8> {
    let mut v = vec![];
    text(&mut v, &w.path);
    map(&mut v, &w.query);
    v.push(w.context.is_some() as u8);
    if let Some(s) = &w.context {
        text(&mut v, s);
    }
    map(&mut v, &w.outlets);
    v
}
pub fn dest(d: &Destination) -> Vec<u8> {
    let mut v = vec![];
    text(&mut v, &d.route);
    v.extend((d.params.len() as u64).to_le_bytes());
    for (k, b) in &d.params {
        text(&mut v, k);
        match b {
            Parameter::Text(s) => {
                v.push(0);
                text(&mut v, s)
            }
            Parameter::Enum(s) => {
                v.push(5);
                text(&mut v, s)
            }
            Parameter::Uint(n) => {
                v.push(1);
                v.extend(n.to_le_bytes())
            }
            Parameter::Bool(b) => v.extend([2, *b as u8]),
            Parameter::SafeUint(n) => {
                v.push(3);
                v.extend(n.to_le_bytes())
            }
            Parameter::SafeInt(n) => {
                v.push(4);
                v.extend(n.to_le_bytes())
            }
        }
    }
    v
}
pub fn tree(x: &Location) -> Vec<u8> {
    let mut v = dest(&x.destination);
    v.push(x.context.is_some() as u8);
    if let Some(d) = &x.context {
        v.extend(dest(d));
    }
    v.extend((x.outlets.len() as u64).to_le_bytes());
    for (k, x) in &x.outlets {
        text(&mut v, k);
        v.extend(tree(x));
    }
    v.push(x.fragment.is_some() as u8);
    if let Some(f) = &x.fragment {
        text(&mut v, f);
    }
    v
}
pub struct Reply(pub Vec<u32>, pub usize);
impl Reply {
    fn get(&self, p: usize, i: usize) -> usize {
        if p == 0 {
            0
        } else {
            self.0[p + i] as usize
        }
    }
    pub fn bytes(&self, p: usize) -> Vec<u8> {
        self.0[p + 1..p + 1 + self.get(p, 0)]
            .iter()
            .map(|&n| n as u8)
            .collect()
    }
    pub fn text(&self, p: usize) -> String {
        String::from_utf8(self.bytes(p)).unwrap()
    }
    pub fn string(&self) -> String {
        self.text(self.1)
    }
    pub fn names(&self) -> BTreeSet<String> {
        let bytes = self.bytes(self.1);
        let mut out = BTreeSet::new();
        let mut i = 0;
        while i < bytes.len() {
            let len = u64::from_le_bytes(bytes[i..i + 8].try_into().unwrap()) as usize;
            i += 8;
            out.insert(String::from_utf8(bytes[i..i + len].to_vec()).unwrap());
            i += len;
        }
        out
    }
    fn list(&self, p: usize) -> impl Iterator<Item = usize> + '_ {
        std::iter::successors(Some(self.get(p, 0)), move |&e| Some(self.get(e, 0)))
            .take_while(|&n| n != 0)
    }
    fn strings(&self, p: usize) -> BTreeMap<String, String> {
        self.list(p)
            .map(|e| (self.text(self.get(e, 1)), self.text(self.get(e, 2))))
            .collect()
    }
    pub fn wire(&self, p: usize) -> Wire {
        let c = self.get(p, 2);
        Wire {
            path: self.text(self.get(p, 0)),
            query: self.strings(self.get(p, 1)),
            context: (c != 0).then(|| self.text(c)),
            outlets: self.strings(self.get(p, 3)),
        }
    }
    pub fn dest(&self, p: usize) -> Destination {
        let params = self
            .list(self.get(p, 1))
            .map(|e| {
                let s = self.text(self.get(e, 2));
                let value = match self.get(e, 3) {
                    0 => Parameter::Text(s),
                    1 => Parameter::Uint(s.parse().unwrap()),
                    2 => Parameter::Bool(s.parse().unwrap()),
                    3 => Parameter::SafeUint(s.parse().unwrap()),
                    4 => Parameter::SafeInt(s.parse().unwrap()),
                    5 => Parameter::Enum(s),
                    _ => unreachable!(),
                };
                (self.text(self.get(e, 1)), value)
            })
            .collect();
        Destination {
            route: self.text(self.get(self.get(p, 0), 0)),
            params,
        }
    }
    fn node(&self, p: usize) -> Location {
        let c = self.get(p, 2);
        let f = self.get(p, 4);
        Location {
            destination: self.dest(p),
            context: (c != 0).then(|| self.dest(c)),
            fragment: (f != 0).then(|| self.text(f)),
            outlets: self
                .list(self.get(p, 3))
                .map(|e| (self.text(self.get(e, 1)), self.node(self.get(e, 2))))
                .collect(),
        }
    }
    pub fn tree(&self, p: usize) -> Location {
        self.node(self.get(p, 1))
    }
    pub fn chain(&self) -> Vec<Destination> {
        self.list(self.1)
            .map(|e| self.dest(self.get(e, 1)))
            .collect()
    }
    fn panes(&self, mut p: usize) -> Vec<Pane> {
        let mut panes = vec![];
        while p != 0 {
            let mut address = vec![];
            let mut x = self.get(p, 1);
            while self.get(x, 5) != 0 {
                address.push(self.text(self.get(x, 6)));
                x = self.get(x, 5);
            }
            address.reverse();
            let mut stack = vec![];
            let mut e = self.get(p, 2);
            while e != 0 {
                stack.push(self.dest(self.get(e, 1)));
                e = self.get(e, 0);
            }
            stack.reverse();
            panes.push(Pane { address, stack });
            p = self.get(p, 0);
        }
        panes.reverse();
        panes
    }
    pub fn projection(&self) -> Projection {
        Projection {
            columns: self.panes(self.get(self.1, 0)),
            modals: self.panes(self.get(self.1, 1)),
        }
    }
}
// K numbers Reason from one in declaration order.
const REASONS: [Reason; 11] = [
    Reason::Table,
    Reason::Syntax,
    Reason::Escape,
    Reason::Utf8,
    Reason::UnknownRoute,
    Reason::UnknownParameter,
    Reason::Duplicate,
    Reason::Missing,
    Reason::Type,
    Reason::Placement,
    Reason::Limit,
];

// The serde traits the original derives for Reason. K's codec (serde.lsrk)
// gives the type and variant names, the indices, and every refusal message;
// this converts the reply and calls the serializer or deserializer.
fn reason_fields(code: u8) -> Vec<String> {
    let r = call(93, &[code], "").expect("K Reason codec");
    let b = r.bytes(r.1);
    let mut fields = vec![];
    let mut at = 0;
    while at + 8 <= b.len() {
        let n = u64::from_le_bytes(b[at..at + 8].try_into().unwrap()) as usize;
        fields.push(String::from_utf8(b[at + 8..at + 8 + n].to_vec()).unwrap());
        at += 8 + n;
    }
    fields
}
fn reason_ident(op: u32, raw: &[u8]) -> Result<Reason, String> {
    let r = call(op, raw, "").expect("K Reason codec");
    let b = r.bytes(r.1);
    match b.first() {
        Some(0) => Ok(REASONS[b[1] as usize]),
        _ => Err(String::from_utf8_lossy(b.get(1..).unwrap_or(&[])).into_owned()),
    }
}
impl serde::Serialize for Reason {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        let code = REASONS.iter().position(|r| r == self).unwrap() as u8 + 1;
        let f = reason_fields(code);
        s.serialize_unit_variant(fix(&f[0]), f[1].parse().unwrap(), fix(&f[2]))
    }
}
impl<'de> serde::Deserialize<'de> for Reason {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        use serde::de::{EnumAccess, Error, VariantAccess, Visitor};
        use std::fmt;
        struct Ident;
        impl<'de> Visitor<'de> for Ident {
            type Value = Reason;
            fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
                f.write_str("variant identifier")
            }
            fn visit_u64<E: Error>(self, n: u64) -> Result<Reason, E> {
                reason_ident(96, &n.to_le_bytes()).map_err(E::custom)
            }
            fn visit_i64<E: Error>(self, n: i64) -> Result<Reason, E> {
                reason_ident(97, &n.to_le_bytes()).map_err(E::custom)
            }
            fn visit_str<E: Error>(self, s: &str) -> Result<Reason, E> {
                reason_ident(94, s.as_bytes()).map_err(E::custom)
            }
            fn visit_bytes<E: Error>(self, b: &[u8]) -> Result<Reason, E> {
                reason_ident(95, b).map_err(E::custom)
            }
        }
        impl<'de> serde::de::DeserializeSeed<'de> for Ident {
            type Value = Reason;
            fn deserialize<D: serde::Deserializer<'de>>(self, d: D) -> Result<Reason, D::Error> {
                d.deserialize_identifier(self)
            }
        }
        struct Whole;
        impl<'de> Visitor<'de> for Whole {
            type Value = Reason;
            fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
                f.write_str("enum Reason")
            }
            fn visit_enum<A: EnumAccess<'de>>(self, a: A) -> Result<Reason, A::Error> {
                let (reason, unit) = a.variant_seed(Ident)?;
                unit.unit_variant()?;
                Ok(reason)
            }
        }
        static VARIANTS: std::sync::OnceLock<Vec<&'static str>> = std::sync::OnceLock::new();
        let variants = VARIANTS.get_or_init(|| (1..=11).map(|c| fix(&reason_fields(c)[2])).collect());
        d.deserialize_enum(fix(&reason_fields(1)[0]), variants, Whole)
    }
}

pub fn run(op: u32, raw: &[u8], replies: &[u8], cfg: &str) -> Result<Reply, Refusal> {
    // The generated ABI carries u32 lengths. Bound the first allocation
    // and stop on an unrepresentable request or a failed reservation.
    let limit = || Refusal {
        reason: Reason::Limit,
        detail: "adapter workspace".into(),
        fix: "reduce the request to fit the available K workspace",
    };
    let bytes = raw
        .len()
        .checked_add(replies.len())
        .and_then(|n| n.checked_add(cfg.len()))
        .filter(|&n| n <= u32::MAX as usize - 64)
        .ok_or_else(limit)?;
    let mut n = 2048 + 32 * bytes.min(32768);
    loop {
        let mut mem = Vec::new();
        mem.try_reserve_exact(n).map_err(|_| limit())?;
        mem.resize(n, 0);
        let h = loc_k::loc_call(&mut mem, op, raw, replies, cfg.as_bytes()).unwrap();
        if mem[1] != 0 {
            if n == u32::MAX as usize {
                return Err(limit());
            }
            n = n.saturating_mul(2).min(u32::MAX as usize);
            continue;
        }
        let r = Reply(mem, h as usize);
        if r.0[2] != 0 {
            let reason = REASONS[r.0[2] as usize - 1];
            return Err(Refusal {
                reason,
                detail: r.text(r.0[3] as usize),
                fix: fix(&r.text(r.0[4] as usize)),
            });
        }
        return Ok(r);
    }
}
pub fn call(op: u32, b: &[u8], cfg: &str) -> Result<Reply, Refusal> {
    run(op, b, &[], cfg)
}
pub fn invoke<S: Spelling + ?Sized>(
    codec: &S,
    table: &Routes,
    op: u32,
    b: &[u8],
) -> Result<Reply, Refusal> {
    let mut replies = vec![];
    loop {
        let r = run(op, b, &replies, table.config())?;
        let arg = r.0[28] as usize;
        match r.0[27] {
            0 => return Ok(r),
            1 => replies.extend(wire(&codec.read(table, &r.text(arg))?)),
            2 => text(&mut replies, &codec.write(table, r.wire(arg))?),
            _ => unreachable!(),
        }
    }
}
pub fn esc(s: &str) -> String {
    call(73, s.as_bytes(), "").unwrap().string()
}
include!("frames.rs");
pub fn sorted(values: Vec<String>) -> Vec<String> {
    let mut data = (values.len() as u64).to_le_bytes().to_vec();
    for value in values {
        text(&mut data, &value);
    }
    let r = call(84, &data, "").unwrap();
    r.list(r.1).map(|e| r.text(r.get(e, 1))).collect()
}

pub fn defs(params: &[Param]) -> String {
    strings(params.iter().map(|d| def(d.name, d.kind, d.required)))
}
pub fn pages(p: Option<&StaticPages>) -> String {
    p.map(|a| format!("+{}", strings(a.0.iter().map(|s| field(s)))))
        .unwrap_or_default()
}
pub fn config(rows: &[Route], domains: &BTreeMap<&str, StaticPages>) -> String {
    rows.iter()
        .map(|r| {
            let places = strings(r.places.iter().map(|p| {
                match p {
                    Place::Main => "M",
                    Place::Context => "C",
                    Place::Outlet(k) => return field(k),
                }
                .to_string()
            }));
            format!(
                "{}|{}|{}|{places}|{}|{}|{}|{}|{}|{}",
                field(r.name),
                field(r.pattern),
                defs(r.params),
                fields(r.contexts),
                r.default_context.map(field).unwrap_or_default(),
                fields(r.outlets),
                r.parent.map(field).unwrap_or_default(),
                r.presentation as u32,
                pages(domains.get(r.name))
            )
        })
        .chain((!domains.is_empty()).then(|| "*".to_string()))
        .collect::<Vec<_>>()
        .join("\n")
}
pub fn declared(
    rows: &[Declared],
    params: &[&str],
    queries: &[&str],
    typed: &[DeclaredParam],
    rules: &[Redirect],
    policies: &[WindowPolicy],
) -> String {
    declared_frame(|i| pages(rows[i].pages.as_ref()), rows, params, queries, typed, rules, policies)
}
