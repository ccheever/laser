use crate::{ffi, Engine};
use exact_collection_api::origin::{collection_id, StoreWhy};
use exact_collection_api::{
    Anchor, ApplyReply, Batch, Collection, CollectionId, Cut, Delta, DeltaEdit, Demand, Descriptor,
    Durability, Page, Refusal, Row, SourceId, SourceState, Span, Value,
};
use exact_collection_door::{
    CollectionOp, CollectionReply, OriginHead, OriginRefusal, OriginWindow, ReplaceRefusal,
};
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
            u32::try_from(ffi::pw_collection(app_id.as_bytes(), name.as_bytes()).unwrap()).ok()?;
        let source = schema
            .sources
            .iter()
            .find(|source| ffi::pw_source(source.collections, collection).unwrap())?;
        let ranked = schema.collection(collection).ok().and_then(ranked);
        Some(Self {
            source: source.id,
            collection,
            ranked,
        })
    }

    pub(crate) fn ranks(self, rows: &[Row]) -> bool {
        let Some(slot) = self.ranked else {
            return true;
        };
        let mut state = [0; 2];
        rows.iter().all(|row| {
            let value = match row.fields.get(slot) {
                Some(Value::Unsigned(p)) => Some(*p),
                _ => None,
            };
            ffi::pw_rank(&mut state, value.is_some(), value.unwrap_or(0)).unwrap()
        })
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
        let head = self.head(engine)?;
        let n = ffi::pw_window(limit as u64).unwrap();
        if n == 0 {
            let rows = Vec::new();
            return Ok(OriginWindow { head, rows });
        };
        let demand = Demand {
            collection: self.collection,
            prefix: Vec::new(),
            anchor: Anchor::Start,
            before: 0,
            after: ffi::pw_after(limit as u64).unwrap(),
            velocity_rows_per_second: 0.0,
        };
        let receipt = engine.open(demand)?;
        let rows = engine
            .current(receipt.lease)
            .map(|view| view.rows().take(n as usize).cloned().collect());
        let closed = engine.close(receipt.lease);
        let rows = match ffi::pw_lease(true, rows.is_ok(), closed.is_ok()).unwrap() {
            1 => return Err(rows.unwrap_err()),
            2 => return Err(closed.unwrap_err()),
            3 => rows.unwrap(),
            _ => unreachable!(),
        };
        Ok(OriginWindow { head, rows })
    }

    pub(crate) fn commit<S: Store>(
        self,
        engine: &mut Engine<'_, S>,
        grant: u64,
        seq: u64,
        rows: &mut Vec<Row>,
    ) -> Result<exact_collection_api::Ack, Refusal> {
        let mut source = engine.source_grant_for(self.source, grant);
        let whole = Span {
            prefix: Vec::new(),
            lo: Cut::Low,
            hi: Cut::High,
        };
        let ticket = match source.begin_page(self.collection, whole) {
            Ok(ticket) => ticket,
            Err(why) => {
                engine.end_grant(grant);
                return Err(why);
            }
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
        engine.end_grant(grant);
        if let Some(Delta {
            edit: DeltaEdit::Replace(page),
            ..
        }) = batch.deltas.into_iter().next()
        {
            *rows = page.rows;
        }
        match (
            ffi::pw_grant(true, matches!(reply, ApplyReply::Repeated(_))).unwrap(),
            reply,
        ) {
            (1, ApplyReply::Accepted(ack)) => Ok(ack),
            (2, _) => Err(Refusal::StatePrecondition),
            (1, ApplyReply::Refused(why)) => Err(why),
            _ => unreachable!(),
        }
    }
}

fn ranked(c: &Collection<'_>) -> Option<usize> {
    let fields: Vec<_> = c.fields.iter().map(|f| f.number).collect();
    let slot = ffi::pw_ranked_slot(
        c.order.len().try_into().unwrap(),
        c.order.first().map_or(0, |p| p.field),
        c.primary,
        &fields,
    )
    .unwrap();
    (slot != u32::MAX).then_some(slot as usize)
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
