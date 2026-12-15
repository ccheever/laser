#![no_std]
extern crate alloc;
mod k {
    include!("bindings.rs");
}
mod json;
use alloc::vec::Vec;
use exact_core::{
    codec::WireKind,
    keyed::{KeyedCollection, KeyedEdit, KeyedReceipt, ReceiptBase, Scalar},
    CoreFault, SlotId,
};
use json::width;
pub use json::Tokens;
#[cfg(debug_assertions)]
#[derive(Clone, Copy, Default, Debug)]
pub struct IngestionCounters {
    pub bytes: u64,
    pub fields: u64,
    pub old_rows: u64,
    pub order_steps: u64,
    pub key_operations: u64,
    pub comparisons: u64,
    pub fallback_entries: u64,
}
#[cfg(not(debug_assertions))]
#[derive(Clone, Copy, Default, Debug)]
pub struct IngestionCounters;
impl IngestionCounters {
    pub fn operations(self) -> u64 {
        #[cfg(debug_assertions)]
        return k::http_operations(&[
            self.bytes,
            self.fields,
            self.old_rows,
            self.order_steps,
            self.key_operations,
            self.comparisons,
            self.fallback_entries,
        ])
        .unwrap();
        #[cfg(not(debug_assertions))]
        0
    }
}
pub struct StreamingJsonDecoder<'a> {
    names: &'a [&'a str],
    fallback_budget: usize,
}
fn base(b: ReceiptBase) -> [u64; 6] {
    [
        b.session,
        b.parent.slot.into(),
        b.parent.generation.into(),
        b.version,
        b.tag.into(),
        b.schema_version.into(),
    ]
}
fn filled<T: Clone>(len: usize, init: T) -> Result<Vec<T>, CoreFault> {
    let mut v = Vec::new();
    v.try_reserve_exact(len)?;
    v.resize(len, init);
    Ok(v)
}
fn descriptors(old: &KeyedCollection) -> Result<Vec<u32>, CoreFault> {
    let fields = old.schema().desc.fields;
    let mut desc = Vec::new();
    desc.try_reserve_exact(fields.len() * 2)?;
    for d in fields {
        desc.extend([d.wire_kind as u32, d.max_len]);
    }
    Ok(desc)
}
fn same(a: &Scalar, b: &Scalar) -> bool {
    a.with_bytes(|x| b.with_bytes(|y| k::http_same(x, y).unwrap()))
}
impl<'a> StreamingJsonDecoder<'a> {
    pub fn new(names: &'a [&'a str], fallback_budget: usize) -> Self {
        Self {
            names,
            fallback_budget,
        }
    }
    pub fn deliver(
        &self,
        session: &mut exact_core::CoreSession,
        cap: exact_core::door::CapabilityRecord,
        receipt: ReceiptBase,
        body: &[u8],
    ) -> Result<IngestionCounters, exact_core::CoreVerdict> {
        use exact_core::door::{CapabilityClass, Completion};
        session.deliver(
            cap,
            Completion {
                class: CapabilityClass::Resource,
                seq: None,
            },
            |t| {
                let mut state = [0];
                let mut advance = |ok, actual: &[u64]| {
                    k::http_turn(ok, &base(receipt), actual, &mut state).unwrap()
                };
                let mut cmd = advance(true, &[]);
                let mut pending = None;
                let mut counters = None;
                loop {
                    cmd = match cmd {
                        1 => {
                            let old = t.collection(receipt.parent);
                            let current = old.map(|v| base(v.base()));
                            let request =
                                advance(old.is_some(), current.as_ref().map_or(&[], |v| &v[..]));
                            if request != 2 {
                                return Err(CoreFault::StaleBase);
                            }
                            let decoded = self.decode(body, old.unwrap());
                            let next = advance(decoded.is_ok(), &[]);
                            let (r, c) = decoded?;
                            pending = Some(r);
                            counters = Some(c);
                            next
                        }
                        3 => {
                            let applied = t.apply_keyed(pending.take().unwrap());
                            let next = advance(applied.is_ok(), &[]);
                            applied?;
                            next
                        }
                        4 => return Ok(counters.take().unwrap()),
                        _ => return Err(CoreFault::StaleBase),
                    };
                }
            },
        )
    }
    pub fn decode(
        &self,
        body: &[u8],
        old: &KeyedCollection,
    ) -> Result<(KeyedReceipt, IngestionCounters), CoreFault> {
        self.decode_stream(body.iter().copied(), old)
    }
    pub fn decode_stream(
        &self,
        bytes: impl Iterator<Item = u8>,
        old: &KeyedCollection,
    ) -> Result<(KeyedReceipt, IngestionCounters), CoreFault> {
        let mut edits = Vec::new();
        let mut state = [0; 2];
        let result = self.ingest(bytes, old, |e| {
            loop {
                match k::http_collect(0, width(edits.capacity())?, &mut state).unwrap() {
                    6 => edits.try_reserve(1)?,
                    1 => break,
                    _ => return Err(CoreFault::IntegerOverflow),
                }
            }
            edits.push(e);
            if k::http_collect(1, width(edits.capacity())?, &mut state).unwrap() != 1 {
                return Err(CoreFault::MalformedRecord);
            }
            Ok(())
        });
        let seal = k::http_collect(
            if result.is_ok() { 2 } else { 3 },
            width(edits.capacity())?,
            &mut state,
        )
        .unwrap();
        let c = result?;
        if seal != 2 || edits.len() != state[1] as usize {
            return Err(CoreFault::MalformedRecord);
        }
        Ok((
            KeyedReceipt {
                base: old.base(),
                edits,
            },
            c,
        ))
    }
    pub fn ingest_body(
        &self,
        body: &[u8],
        old: &KeyedCollection,
        sink: &mut dyn FnMut(KeyedEdit) -> Result<(), CoreFault>,
    ) -> Result<IngestionCounters, CoreFault> {
        self.ingest(body.iter().copied(), old, sink)
    }
    pub fn ingest(
        &self,
        bytes: impl Iterator<Item = u8>,
        old: &KeyedCollection,
        sink: impl FnMut(KeyedEdit) -> Result<(), CoreFault>,
    ) -> Result<IngestionCounters, CoreFault> {
        let (mut json, max) = self.tokenizer(bytes, old)?;
        self.read_rows(&mut json, max, old, sink)
    }
    fn tokenizer<I: Iterator<Item = u8>>(
        &self,
        input: I,
        old: &KeyedCollection,
    ) -> Result<(Tokens<I>, usize), CoreFault> {
        width(old.schema().desc.fields.len() * 2)?;
        let (b, e) = json::names_blob(self.names)?;
        let mut limits = [0; 2];
        if !k::http_schema(
            &b,
            &e,
            &descriptors(old)?,
            self.fallback_budget as u64,
            &mut limits,
        )
        .unwrap()
        {
            return Err(CoreFault::InvalidPlan);
        }
        Ok((Tokens::new(input, limits[1] as usize), limits[0] as usize))
    }
    fn read_rows(
        &self,
        json: &mut Tokens<impl Iterator<Item = u8>>,
        max: usize,
        old: &KeyedCollection,
        mut sink: impl FnMut(KeyedEdit) -> Result<(), CoreFault>,
    ) -> Result<IngestionCounters, CoreFault> {
        #[cfg(debug_assertions)]
        let (start, keys) = (old.order().counters().tree_steps, old.key_operations());
        let desc = descriptors(old)?;
        let mut seen = filled(self.names.len(), 0)?;
        let (mut grammar, mut state, mut cost) = ([0; 6], [0; 14], [0; 7]);
        cost[0] = self.fallback_budget as u64;
        let schema = old.schema();
        let field = schema.key_field;
        let mut fields = filled(self.names.len(), Scalar::Null)?;
        let n = old.order().len() as usize;
        let old_count = width(n)?;
        let field_count = width(fields.len())?;
        let mut cursor = old.iter();
        let mut head = [0u64];
        let mut slots = Vec::new();
        let mut hashes = Vec::new();
        let mut nodes = Vec::new();
        let mut storage = Vec::new();
        let mut index = |key: &Scalar, rank: u32, cost: &mut [u64]| {
            if hashes.is_empty() {
                hashes = filled(n + 1, 0)?;
                nodes = filled(4 * (n + 1), 0)?;
            }
            key.with_bytes(|b| loop {
                width(b.len())?;
                let q = k::http_index(
                    old.base().session,
                    b,
                    rank,
                    &mut hashes,
                    &mut nodes,
                    &mut storage,
                    cost,
                )
                .unwrap();
                if q != u32::MAX {
                    return Ok::<u32, CoreFault>(q);
                }
                storage.try_reserve(b.len())?;
                width(storage.capacity())?;
                storage.resize(storage.capacity(), 0);
            })
        };
        let mut links = Vec::new();
        let mut runs = Vec::new();
        let mut work = Vec::new();
        let mut actions = Vec::new();

        let mut inserts = Vec::<Option<Vec<Scalar>>>::new();
        let mut positions = Vec::new();
        let mut reply = 0;
        loop {
            let cmd =
                k::http_rows(reply, &desc, &positions, &mut seen, &mut grammar, &mut cost).unwrap();
            reply = 0;
            match cmd {
                0..=255 => json.expect(cmd as u8)?,
                256..=511 => reply = json.take(cmd as u8) as u32,
                512 => {
                    reply = json
                        .name(self.names, max)?
                        .map_or(Ok(0), |i| width(i + 1))?
                }
                513 => {
                    let i = grammar[1] as usize - 1;
                    let d = &schema.desc.fields[i];
                    let v = json.value(d.wire_kind, d.max_len)?;
                    reply = v.with_bytes(|b| width(b.len()))?;
                    fields[i] = v;
                }
                514 => json.skip(0)?,
                516 => {
                    json.space();
                    reply = json.peek().is_some() as u32
                }
                518 => return Err(CoreFault::MalformedRecord),
                519 => return Err(CoreFault::IntegerOverflow),
                520 => sink(KeyedEdit::Insert {
                    at: grammar[5],
                    fields: inserts[grammar[3] as usize - 1].take().unwrap(),
                })?,
                521 => break,
                515 | 517 => {
                    let mut answer = 0;
                    let mut prior = None;
                    loop {
                        let ids: &mut [u64] = if slots.is_empty() {
                            &mut head
                        } else {
                            &mut slots
                        };
                        let op = k::http_resolve(
                            old_count,
                            answer,
                            cmd == 517,
                            ids,
                            &mut state,
                            &mut cost,
                            &mut links,
                            &mut runs,
                            &mut work,
                            &mut actions,
                        )
                        .unwrap();
                        answer = 0;
                        let id = |rank: u32| -> SlotId {
                            let packed = ids[if ids.len() == 1 { 0 } else { rank as usize - 1 }];
                            SlotId {
                                slot: (packed >> 32) as u32,
                                generation: packed as u32,
                            }
                        };
                        match op {
                            30 => {
                                let next = cursor.next();
                                let (slot, generation) =
                                    next.map_or((0, 0), |v| (v.slot, v.generation));
                                k::http_slot(next.is_some(), slot, generation, &mut state, ids)
                                    .unwrap();
                            }
                            31 => return Err(CoreFault::StaleBase),
                            3 => return Err(CoreFault::BudgetExceeded),
                            20 => answer = index(&fields[field], 0, &mut cost)?,
                            21 => {
                                let key =
                                    &old.row(id(state[13])).ok_or(CoreFault::StaleBase)?.fields()
                                        [field];
                                prior = Some(key);
                                answer = same(key, &fields[field]) as u32
                            }
                            22 => answer = old.has_key(&fields[field]) as u32,
                            23 => {
                                // K requests a queue only after charging fallback. No
                                // earlier rank can be referenced again except this head.
                                if slots.is_empty() {
                                    width(4 * (n + 1))?;
                                    slots = filled(n, 0)?;
                                    slots[state[0] as usize] = head[0];
                                    links = filled(4 * (n + 1), 0)?;
                                    runs = filled(2 * n, 0)?;
                                    work = filled(2 * n + 1, 0)?;
                                    actions = filled(n, 0)?;
                                }
                                answer = index(prior.unwrap(), state[0] + 1, &mut cost)?;
                            }
                            24 => {
                                let slot = id(state[13]);
                                let current = old.row(slot).ok_or(CoreFault::StaleBase)?.fields();
                                let mut i = 0;
                                loop {
                                    let field_index = width(i)?;
                                    let decision = current[i].with_bytes(|a| {
                                        fields[i].with_bytes(|b| {
                                            k::http_difference(
                                                field_index,
                                                field_count,
                                                a,
                                                b,
                                                &mut cost,
                                            )
                                            .unwrap()
                                        })
                                    });
                                    match decision {
                                        0 => i += 1,
                                        1 => break,
                                        2 => {
                                            sink(KeyedEdit::Update {
                                                id: slot,
                                                fields: core::mem::replace(
                                                    &mut fields,
                                                    filled(self.names.len(), Scalar::Null)?,
                                                ),
                                            })?;
                                            break;
                                        }
                                        _ => unreachable!(),
                                    }
                                }
                                break;
                            }
                            25 => {
                                while k::http_hold(&mut grammar, &mut positions).unwrap() == 6 {
                                    positions.try_reserve(1)?;
                                    width(positions.capacity())?;
                                    positions.resize(positions.capacity(), 0);
                                }
                                inserts.try_reserve(1)?;
                                inserts.push(Some(core::mem::replace(
                                    &mut fields,
                                    filled(self.names.len(), Scalar::Null)?,
                                )));
                                break;
                            }
                            26 | 27 => {
                                let slot = old.order().select_logical(state[8] - 1)?;
                                if op == 26 {
                                    sink(KeyedEdit::MoveBefore {
                                        id: slot,
                                        anchor: (state[13] != 0).then(|| id(state[13])),
                                    })?
                                }
                            }
                            28 => sink(KeyedEdit::Delete(id(state[13])))?,
                            29 => break,
                            _ => unreachable!(),
                        }
                    }
                }
                _ => unreachable!(),
            }
        }
        #[cfg(debug_assertions)]
        {
            let mut v = [0; 7];
            if !k::http_counts(
                json.bytes,
                start,
                old.order().counters().tree_steps,
                keys,
                old.key_operations(),
                &cost,
                &mut v,
            )
            .unwrap()
            {
                return Err(CoreFault::IntegerOverflow);
            }
            return Ok(IngestionCounters {
                bytes: v[0],
                fields: v[1],
                old_rows: v[2],
                order_steps: v[3],
                key_operations: v[4],
                comparisons: v[5],
                fallback_entries: v[6],
            });
        }
        #[cfg(not(debug_assertions))]
        Ok(IngestionCounters)
    }
}
pub use k::http_probe;
