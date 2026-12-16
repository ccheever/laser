use crate::{Engine, ffi};
use exact_collection_api::origin::StoreWhy;
use exact_collection_api::{
    Anchor, ApplyReply, Batch, Collection, CollectionId, Cut, Delta, DeltaEdit, Demand, Descriptor,
    Durability, Page, Refusal, Row, SourceId, SourceState, Span, Value,
};
use exact_collection_door::{OriginHead, OriginRefusal, OriginWindow};
use exact_store_api::Store;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Served {
    pub(crate) source: SourceId,
    pub(crate) collection: CollectionId,
    pub(crate) ranked: Option<usize>,
}

pub(crate) struct Part {
    pub(crate) served: Served,
    #[cfg(test)]
    pub(crate) seed: crate::tests::Seed,
    #[cfg(test)]
    pub(crate) waited: bool,
}

#[derive(Default)]
pub(crate) struct Lookups(#[cfg(test)] pub(crate) usize);

impl Lookups {
    fn count(&mut self) {
        #[cfg(test)]
        {
            self.0 += 1;
        }
    }
}

#[cfg(test)]
pub(crate) const PASSES: u32 = 40;

impl Part {
    pub(crate) fn new(served: Served) -> Self {
        Self {
            served,
            #[cfg(test)]
            seed: Default::default(),
            #[cfg(test)]
            waited: false,
        }
    }
}
impl Served {
    pub(crate) fn of(
        schema: &Descriptor<'_>,
        app_id: &str,
        name: &str,
        lookups: &mut Lookups,
    ) -> Option<Self> {
        lookups.count();
        let collection =
            u32::try_from(ffi::pw_collection(app_id.as_bytes(), name.as_bytes()).ok()?).ok()?;
        let mut cursor = [0; 2];
        let count = schema.sources.len() as u64;
        let mut action =
            ffi::pw_find_source(&mut cursor, count, collection, 0, &[], true, true).unwrap();
        while action == 1 {
            let item = &schema.sources[cursor[0] as usize];
            let mut ids = item.collections;
            loop {
                let (window, rest) = ids.split_at(ids.len().min(65536));
                action = ffi::pw_find_source(
                    &mut cursor,
                    count,
                    collection,
                    item.id,
                    window,
                    false,
                    rest.is_empty(),
                )
                .unwrap();
                if action != 3 {
                    break;
                }
                ids = rest;
            }
        }
        if action == 0 {
            return None;
        }
        let ranked = match schema.collection(collection) {
            Ok(c) => ranked(c),
            Err(_) => None,
        };
        Some(Self {
            source: cursor[1] as u32,
            collection,
            ranked,
        })
    }

    pub(crate) fn ranks(self, rows: &[Row]) -> bool {
        let slot = self.ranked.map_or(u64::MAX, |v| v as u64);
        let mut cursor = [0; 3];
        let count = rows.len() as u64;
        let mut action = ffi::pw_positions(&mut cursor, count, slot, true, false, 0).unwrap();
        while action == 1 {
            let value = match rows[cursor[2] as usize].fields.get(slot as usize) {
                Some(Value::Unsigned(p)) => Some(*p),
                _ => None,
            };
            action = ffi::pw_positions(
                &mut cursor,
                count,
                slot,
                false,
                value.is_some(),
                value.unwrap_or(0),
            )
            .unwrap();
        }
        action == 2
    }

    pub(crate) fn head<S: Store>(self, engine: &Engine<'_, S>) -> Result<OriginHead, Refusal> {
        let resume = engine.resume(self.source)?;
        Ok(OriginHead {
            seq: resume.head,
            last_op: None,
        })
    }

    pub(crate) fn read<S: Store>(
        self,
        engine: &mut Engine<'_, S>,
        limit: usize,
    ) -> Result<OriginWindow, Refusal> {
        let mut v = [0; 3];
        let mut request = ffi::pw_view(&mut v, 0, true, limit as u64).unwrap();
        let (mut head, mut lease, mut rows, mut error) = (None, None, None, None);
        loop {
            let completion = match request {
                1 => self.head(engine).map(|h| head = Some(h)),
                2 => engine
                    .open(Demand {
                        collection: self.collection,
                        prefix: Vec::new(),
                        anchor: Anchor::Start,
                        before: 0,
                        after: v[1],
                        velocity_rows_per_second: 0.0,
                    })
                    .map(|r| lease = Some(r.lease)),
                3 => {
                    rows = Some(
                        engine
                            .current(lease.unwrap())
                            .map(|view| view.rows().take(v[0] as usize).cloned().collect()),
                    );
                    request = ffi::pw_view(&mut v, 3, rows.as_ref().unwrap().is_ok(), limit as u64)
                        .unwrap();
                    continue;
                }
                4 => engine.close(lease.unwrap()),
                0 => return Err(error.unwrap()),
                5 => {
                    return Ok(OriginWindow {
                        head: head.unwrap(),
                        rows: Vec::new(),
                    });
                }
                6 | 7 => {
                    return rows.unwrap().map(|rows| OriginWindow {
                        head: head.unwrap(),
                        rows,
                    });
                }
                _ => unreachable!(),
            };
            error = completion.err();
            request = ffi::pw_view(&mut v, request, error.is_none(), limit as u64).unwrap();
        }
    }

    pub(crate) fn commit<S: Store>(
        self,
        engine: &mut Engine<'_, S>,
        grant: u64,
        seq: u64,
        rows: &mut Vec<Row>,
    ) -> Result<exact_collection_api::Ack, Refusal> {
        let mut b = [0; 2];
        let mut request = |event, result| ffi::pw_batch_request(&mut b, event, result).unwrap();
        let mut source = match request(0, 0) {
            1 => engine.source_grant_for(self.source, grant),
            _ => unreachable!(),
        };
        let whole = Span {
            prefix: Vec::new(),
            lo: Cut::Low,
            hi: Cut::High,
        };
        let begin = source.begin_page(self.collection, whole);
        let ticket = match request(1, begin.is_err() as u32) {
            2 => begin.unwrap(),
            3 => {
                engine.end_grant(grant);
                match request(3, 0) {
                    0 => return Err(begin.unwrap_err()),
                    _ => unreachable!(),
                }
            }
            _ => unreachable!(),
        };
        let page = Page {
            ticket,
            served_position: None,
            rows: std::mem::take(rows),
        };
        let batch = Batch {
            source: self.source,
            seq,
            state: SourceState::Keep,
            durability: Durability::Strict,
            deltas: vec![Delta {
                collection: self.collection,
                edit: DeltaEdit::Replace(page),
            }],
        };
        let reply = source.apply(&batch);
        match request(
            2,
            match reply {
                ApplyReply::Repeated(_) => 2,
                ApplyReply::Accepted(_) => 1,
                _ => 0,
            },
        ) {
            3 => engine.end_grant(grant),
            _ => unreachable!(),
        }
        let restore = request(3, 0);
        if let (
            4,
            Some(Delta {
                edit: DeltaEdit::Replace(page),
                ..
            }),
        ) = (restore, batch.deltas.into_iter().next())
        {
            *rows = page.rows;
        }
        match (request(4, 0), reply) {
            (5, ApplyReply::Accepted(ack)) => Ok(ack),
            (6, _) => Err(Refusal::StatePrecondition),
            (5, ApplyReply::Refused(why)) => Err(why),
            _ => unreachable!(),
        }
    }
}

fn ranked(c: &Collection<'_>) -> Option<usize> {
    let count = c.order.len() as u64;
    let field = c.order.first().map_or(0, |p| p.field);
    for ids in c.primary.chunks(65536) {
        if ffi::pw_ranked_slot(count, field, ids, true, 0).unwrap() == u64::MAX {
            return None;
        }
    }
    let mut offset = 0;
    for window in c.fields.chunks(256) {
        let mut ids = [0; 256];
        for (dst, f) in ids.iter_mut().zip(window) {
            *dst = f.number;
        }
        let slot = ffi::pw_ranked_slot(count, field, &ids[..window.len()], false, offset).unwrap();
        if slot == u64::MAX {
            return None;
        }
        if slot != u64::MAX - 1 {
            return Some(slot as usize);
        }
        offset += window.len() as u64;
    }
    None
}

pub(crate) fn port(why: Refusal) -> OriginRefusal {
    match ffi::pw_port(crate::failure(&why)).unwrap() {
        1 => OriginRefusal::Store(StoreWhy::RetryWhenAvailable),
        2 => OriginRefusal::Store(StoreWhy::ReopenStore),
        3 => OriginRefusal::RecoveryRequired,
        5 => OriginRefusal::Store(StoreWhy::FreeSpaceAndRetry),
        7 => OriginRefusal::Descriptor,
        9 => OriginRefusal::Damaged,
        _ => unreachable!(),
    }
}
pub(crate) fn open_error(why: exact_collection_api::DescriptorError) -> crate::Refused {
    use exact_collection_api::DescriptorError::*;
    let (kind, code) = match &why {
        PagedOwnershipChanged(_) => (1, 0),
        PagedSourceOwnershipChanged(_) => (2, 0),
        OpenStore(_, e) | OpenSource(_, e) => (3, crate::failure(e)),
        _ => (4, 0),
    };
    match (ffi::pw_open_error(kind, code).unwrap(), why) {
        (1, _) => crate::Refused::MigrationRequired,
        (2, PagedSourceOwnershipChanged(id)) => crate::Refused::SourceMigrationRequired(id),
        (3, OpenStore(_, e) | OpenSource(_, e)) => crate::Refused::Origin(port(e)),
        (4, _) => crate::Refused::Partition(OriginRefusal::Descriptor),
        _ => unreachable!(),
    }
}

#[cfg(test)]
pub(crate) fn passing(why: &Refusal) -> bool {
    ffi::pw_passing(crate::failure(why)).unwrap()
}
