#![no_std]
extern crate alloc;
mod k {
    include!("bindings.rs");
}
mod json;
use alloc::{vec, vec::Vec};
use exact_core::{
    codec::{KeyedIndex, WireKind},
    keyed::{KeyedCollection, KeyedEdit, KeyedReceipt, ReceiptBase, Scalar},
    CoreFault, SlotId,
};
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
fn descriptors(old: &KeyedCollection) -> Vec<u32> {
    old.schema()
        .desc
        .fields
        .iter()
        .flat_map(|d| [d.wire_kind as u32, d.max_len])
        .collect()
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
                let old = t.collection(receipt.parent).ok_or(CoreFault::StaleBase)?;
                if !k::http_deliver(&base(receipt), &base(old.base())).unwrap() {
                    return Err(CoreFault::StaleBase);
                }
                let (r, c) = self.decode(body, old)?;
                t.apply_keyed(r)?;
                Ok(c)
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
        let c = self.ingest(bytes, old, |e| {
            edits.try_reserve(1)?;
            edits.push(e);
            Ok(())
        })?;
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
        let (b, e) = json::names_blob(self.names);
        let mut limits = [0; 2];
        if !k::http_schema(
            &b,
            &e,
            &descriptors(old),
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
        let desc = descriptors(old);
        let mut seen = vec![0; self.names.len()];
        let (mut grammar, mut state, mut cost) = ([0; 5], [0; 11], [0; 5]);
        cost[0] = self.fallback_budget as u64;
        let schema = old.schema();
        let field = schema.key_field;
        let mut fields = vec![Scalar::Null; self.names.len()];
        let ids: Vec<SlotId> = old.iter().collect();
        let slots: Vec<u64> = ids
            .iter()
            .map(|x| ((x.slot as u64) << 32) | x.generation as u64)
            .collect();
        let id = |rank: u32| ids[rank as usize - 1];
        let row = |rank| old.row(id(rank)).ok_or(CoreFault::StaleBase);
        let n = slots.len();
        let mut links = vec![0; 4 * (n + 1)];
        let mut runs = vec![0; 2 * n];
        let mut work = vec![0; 2 * n + 1];
        let mut actions = vec![0; n];
        let mut index = KeyedIndex::new(old.base().session);
        let mut inserts = alloc::collections::VecDeque::new();
        let mut reply = 0;
        loop {
            let cmd = k::http_rows(reply, &desc, &mut seen, &mut grammar, &mut cost).unwrap();
            reply = 0;
            match cmd {
                0..=255 => json.expect(cmd as u8)?,
                256..=511 => reply = json.take(cmd as u8) as u32,
                512 => reply = json.name(self.names, max)?.map_or(0, |i| i as u32 + 1),
                513 => {
                    let i = grammar[1] as usize - 1;
                    let d = &schema.desc.fields[i];
                    let v = json.value(d.wire_kind, d.max_len)?;
                    reply = v.with_bytes(|b| b.len() as u32);
                    fields[i] = v;
                }
                514 => json.skip(0)?,
                516 => {
                    json.space();
                    reply = json.peek().is_some() as u32
                }
                518 => return Err(CoreFault::MalformedRecord),
                519 => return Err(CoreFault::IntegerOverflow),
                520 => sink(inserts.pop_front().unwrap())?,
                521 => break,
                515 | 517 => {
                    let mut answer = 0;
                    let mut prior = None;
                    loop {
                        let op = k::http_resolve(
                            n as u32,
                            answer,
                            cmd == 517,
                            &slots,
                            &mut state,
                            &mut cost,
                            &mut links,
                            &mut runs,
                            &mut work,
                            &mut actions,
                        )
                        .unwrap();
                        answer = 0;
                        match op {
                            3 => return Err(CoreFault::BudgetExceeded),
                            20 => {
                                answer = fields[field].with_bytes(|b| index.lookup(b)).unwrap_or(0)
                                    as u32
                            }
                            21 => {
                                let key = &row(state[0] + 1)?.fields()[field];
                                prior = Some(key);
                                answer = same(key, &fields[field]) as u32
                            }
                            22 => answer = old.has_key(&fields[field]) as u32,
                            23 => {
                                answer =
                                    prior.unwrap().with_bytes(|b| -> Result<u32, CoreFault> {
                                        if let Some(q) = index.lookup(b) {
                                            return Ok(q as u32);
                                        }
                                        index.insert(b, state[0] as usize + 1)?;
                                        Ok(state[0] + 1)
                                    })?;
                            }
                            24 => {
                                let prior = row(state[4])?;
                                let mut equal = true;
                                for (a, b) in prior.fields().iter().zip(&fields) {
                                    cost[3] += 1;
                                    if !same(a, b) {
                                        equal = false;
                                        break;
                                    }
                                }
                                if !equal {
                                    sink(KeyedEdit::Update {
                                        id: id(state[4]),
                                        fields: core::mem::replace(
                                            &mut fields,
                                            vec![Scalar::Null; self.names.len()],
                                        ),
                                    })?
                                }
                                break;
                            }
                            25 => {
                                inserts.try_reserve(1)?;
                                inserts.push_back(KeyedEdit::Insert {
                                    at: grammar[2],
                                    fields: core::mem::replace(
                                        &mut fields,
                                        vec![Scalar::Null; self.names.len()],
                                    ),
                                });
                                grammar[4] += 1;
                                break;
                            }
                            26 | 27 => {
                                let slot = old.order().select_logical(state[8] - 1)?;
                                if op == 26 {
                                    sink(KeyedEdit::MoveBefore {
                                        id: slot,
                                        anchor: (state[10] != 0).then(|| id(state[10])),
                                    })?
                                }
                            }
                            28 => sink(KeyedEdit::Delete(id(state[9])))?,
                            29 => break,
                            _ => unreachable!(),
                        }
                    }
                }
                _ => unreachable!(),
            }
        }
        #[cfg(debug_assertions)]
        return Ok(IngestionCounters {
            bytes: json.bytes,
            fields: cost[4],
            old_rows: cost[2],
            order_steps: old.order().counters().tree_steps - start,
            key_operations: index.operations() + old.key_operations() - keys,
            comparisons: cost[3],
            fallback_entries: cost[1],
        });
        #[cfg(not(debug_assertions))]
        Ok(IngestionCounters)
    }
}
