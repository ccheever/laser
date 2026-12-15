use crate::{
    transport::{list, Inline, Raw, Words},
    Collection, Row, Value,
};
#[cfg(test)]
use std::{collections::HashMap, hash::Hasher};

pub const NUMBER_KEY_MAX: u64 = (1 << 53) - 1;
pub struct Plan {
    heap: Words,
    plan: u32,
}

fn step(h: &mut Words, op: u32, p: u32, a: u32, b: u32, raw: &str) -> u32 {
    ca_boundary::ffi::ca_view(op, p, a, b, raw.as_bytes(), h).unwrap()
}
fn failure(h: &[u64]) -> Refusal {
    let kind = match h[1] {
        211 => Kind::Case,
        212 => Kind::InexactNumber,
        213 => Kind::RepeatedKey,
        214 => Kind::ProjectionTooWide,
        x => panic!("view {x}"),
    };
    Refusal {
        row: (h[2] != u32::MAX as u64).then_some(h[2] as usize),
        field: (h[4] != 0).then_some(h[3] as u32),
        kind,
    }
}
fn answer<'a>(item: impl View<'a>, request: u64) -> (u32, &'a str) {
    let item = if request >= 4 {
        match item.option() {
            None => return (1, ""),
            Some(None) => return (3, ""),
            Some(Some(value)) => value,
        }
    } else {
        item
    };
    match request % 4 {
        1 => item.text().map_or((1, ""), |s| (5, s)),
        2 => item.boolean().map_or((1, ""), |b| (6 + b as u32, "")),
        _ => (1, ""),
    }
}
impl Plan {
    fn prepare(c: &Collection<'_>, field: Option<u32>) -> Result<Self, PlanRefusal> {
        let spec = c.spec();
        let mut h = Words::new(spec.len() * 5 + 128);
        loop {
            let plan = ca_boundary::ffi::ca_prepare(
                &spec,
                field.is_some(),
                field.unwrap_or_default(),
                &mut h,
            )
            .unwrap();
            let id = h[2] as u32;
            use PlanRefusal::*;
            return Err(match h[1] {
                0 => {
                    h.resize(h[0] as usize, 0);
                    return Ok(Self { heap: h, plan });
                }
                13 => {
                    h.resize(h.len() * 2, 0);
                    continue;
                }
                201 => Bytes(id),
                202 => EmptyPrimary,
                203 => MissingProjection(id),
                204 => NullableProjection(id),
                205 => InvalidPrefix,
                206 => ProjectionTooWide(id),
                x => panic!("plan {x}"),
            });
        }
    }
    pub fn new(c: &Collection<'_>) -> Result<Self, PlanRefusal> {
        Self::prepare(c, None)
    }
    pub fn with_served_position(c: &Collection<'_>, field: u32) -> Result<Self, PlanRefusal> {
        Self::prepare(c, Some(field))
    }
    pub fn bound_number_keys(mut self) -> Self {
        step(&mut self.heap, 1, self.plan, 0, 0, "");
        self
    }
    pub fn served_window(&self, collection: u32, rows: &[crate::Presented]) -> bool {
        let mut h = self.heap.clone();
        let r = list(&mut h, rows);
        h[0] = h.len() as u64;
        h.resize(h.len() + 4 * rows.len() + 8, 0);
        step(&mut h, 2, self.plan, collection, r as u32, "") != 0
    }
    pub fn convert<'a>(&self, reply: impl View<'a>) -> Result<Vec<Row>, Refusal> {
        self.read(reply, false)
    }
    pub fn convert_flat<'a>(&self, reply: impl View<'a>) -> Result<Vec<Row>, Refusal> {
        self.read(reply, true)
    }
    fn read<'a>(&self, reply: impl View<'a>, flat: bool) -> Result<Vec<Row>, Refusal> {
        let mut h = self.heap.clone();
        let width = h[h[self.plan as usize + 2] as usize] as usize;
        h.resize(1024.max(h.len() + 256 + width), 0);
        let mut loans = Inline::<&str, 64>::new(0);
        let mut rows = reply.list();
        let state = step(&mut h, 3, self.plan, flat as u32, rows.is_some() as u32, "");
        if h[1] != 0 {
            return Err(failure(&h));
        }
        let mut request = 1;
        let mut fields = None;
        while request != 0 {
            let reserve = h[0] as usize + 256 + width + h[state as usize + 3] as usize;
            if reserve > h.len() {
                h.resize(reserve.max(h.len() * 2), 0);
            }
            match request {
                1 => {
                    let next = rows.as_mut().unwrap().next();
                    fields = next.and_then(|v| v.record());
                    request = step(
                        &mut h,
                        4,
                        state,
                        next.is_some() as u32,
                        fields.is_some() as u32,
                        "",
                    );
                }
                2 => {
                    let (tag, s) = fields
                        .as_mut()
                        .unwrap()
                        .next()
                        .map_or((0, ""), |v| answer(v, h[5]));
                    request = step(
                        &mut h,
                        5,
                        state,
                        tag,
                        u32::try_from(loans.len() + 1).expect("loan index exceeds the K ABI"),
                        s,
                    );
                    if h[6] != 0 {
                        loans.push(s);
                    }
                }
                _ => unreachable!(),
            }
            if h[1] != 0 {
                return Err(failure(&h));
            }
        }
        let root = h[state as usize + 11] as usize;
        Ok(h[root + 1..root + 1 + h[root] as usize]
            .iter()
            .map(|&v| {
                let p = v as usize;
                let fields = h[p + 2] as usize;
                let values = h[fields + 1..fields + 1 + h[fields] as usize]
                    .iter()
                    .map(|&at| {
                        let i = at as usize;
                        if h[i] == 5 && h[i + 1] > u32::MAX as u64 {
                            Value::Text(loans[h[i + 1] as u32 as usize - 1].to_owned())
                        } else {
                            Value::lift(&h, at)
                        }
                    })
                    .collect();
                Row {
                    shape: h[p] as u32,
                    version: h[p + 1] as u32,
                    fields: values,
                }
            })
            .collect())
    }
}

// The private test injects a hasher whose every result is zero. Keep the
// lease in the supplied test container and force a single K bucket.
#[cfg(test)]
struct Key<'a> {
    slots: &'a [usize],
    fields: &'a [Value],
}
#[cfg(test)]
fn remember_key<'a, S: std::hash::BuildHasher>(
    keys: &mut HashMap<u64, Words, S>,
    _: usize,
    _: impl Fn(usize) -> &'a [Value],
    key: Key<'_>,
) -> bool {
    let h = keys.entry(0).or_insert_with(|| Words::new(8));
    let slots = key
        .slots
        .iter()
        .map(|&i| u32::try_from(i).unwrap())
        .collect::<Vec<_>>()
        .lower(h);
    let fields = list(h, key.fields);
    h[0] = h.len() as u64;
    h.resize(h.len() + 8, 0);
    let result = step(
        h,
        6,
        0,
        u32::try_from(slots).unwrap(),
        u32::try_from(fields).unwrap(),
        "",
    );
    h.resize(h[0] as usize, 0);
    result != 0
}
