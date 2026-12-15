// Appended to a scratch copy of src/scene_delta.rs as a child module while
// the crate's own tests run. The copy's `Pending::compose` is renamed
// `compose_original`, unchanged; this `compose` reads what K's compose is
// told (without counting a row read), calls it, and appends one record of
// 24 words to the harvest's log: the record the slot held
// (kind, extended byte, bytes), the facts (scene/compose.lsrk CORE_SC_*),
// the new row's size and extended bits, the pending counts, the slot, the
// status, the record the slot holds after (kind, directed, promoted,
// extended byte, original kept, bytes) and the pending counts after.
use super::*;
extern crate std;
use std::io::Write;

static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
// The harvest writes the log's path here (short enough to open without
// allocating).
const LOG: &str = "K_SCENE_LOG_PATH";

fn kind(e: &StoredEdit) -> u64 {
    match e {
        StoredEdit::Created(_) => 1,
        StoredEdit::Updated(_) => 2,
        StoredEdit::Removed(_) => 3,
    }
}

fn code(r: &Result<(), CoreFault>) -> u64 {
    match r {
        Ok(()) => 0,
        Err(CoreFault::OutOfBounds) => 10,
        Err(CoreFault::AllocationRefused) => 11,
        Err(CoreFault::IntegerOverflow) => 16,
        Err(_) => 99,
    }
}

fn held(p: &Pending, slot: u32) -> [u64; 6] {
    p.edits
        .at(slot, |h| {
            h.read(|r| {
                [
                    kind(&r.edit),
                    u64::from(r.directed),
                    u64::from(r.promoted),
                    u64::from(r.extended),
                    u64::from(r.original.borrow().is_some()),
                    r.bytes() as u64,
                ]
            })
        })
        .unwrap_or([0; 6])
}

impl Pending {
    pub fn compose(
        &mut self,
        base: &ReaderProjection,
        id: SlotId,
        new: Option<Handle<TextNode>>,
        extended: Option<Extended>,
        directed: bool,
        #[cfg(debug_assertions)] counts: &mut CoreCounters,
    ) -> Result<(), CoreFault> {
        let previous = self.edits.at(id.slot, |h| {
            h.read(|r| (kind(&r.edit), u64::from(r.extended), r.bytes() as u64, r.original.borrow().clone()))
        });
        let original = match &previous {
            Some((_, _, _, o)) => o.clone(),
            None => base.nodes.at(id.slot, Clone::clone),
        };
        let old = original.as_ref().map(|h| h.read(Clone::clone)).filter(|n| n.id == id);
        let base_directed = base
            .directed
            .as_ref()
            .and_then(|t| t.at(id.slot, |h| h.read(|s| *s)))
            == Some(id);
        let mut facts = 0u64;
        facts |= u64::from(old.is_some());
        facts |= u64::from(new.is_some()) << 1;
        if let (Some(o), Some(n)) = (&old, &new) {
            facts |= u64::from(n.read(|n| n != o)) << 2;
        }
        facts |= u64::from(base.extended(id).is_some()) << 3;
        facts |= u64::from(base.extended(id) == extended) << 4;
        facts |= u64::from(extended.is_some()) << 5;
        facts |= u64::from(base_directed) << 6;
        facts |= u64::from(old.as_ref().is_some_and(|n| n.layout.is_some_and(|l| l.parent.is_some()))) << 7;
        facts |= u64::from(directed) << 8;
        facts |= u64::from(new.as_ref().is_some_and(|n| n.read(|n| n.layout.is_some()))) << 9;
        let size = new.as_ref().map_or(0, |n| {
            n.read(|n| n.text.len() + n.properties.bytes() + n.layout.map_or(0, |l| l.wire_size()))
        }) as u64;
        let mut rec = [0u64; 24];
        let (pk, pe, pb) = previous.as_ref().map_or((0, 0, 0), |p| (p.0, p.1, p.2));
        rec[..10].copy_from_slice(&[
            pk,
            pe,
            pb,
            facts,
            size,
            extended.map_or(0, |e| u64::from(e.bits())),
            self.bytes as u64,
            u64::from(self.updates),
            u64::from(self.updated_slots),
            u64::from(id.slot),
        ]);
        drop((previous, original, old));
        let result = self.compose_original(
            base,
            id,
            new,
            extended,
            directed,
            #[cfg(debug_assertions)]
            counts,
        );
        rec[10] = code(&result);
        rec[11..17].copy_from_slice(&held(self, id.slot));
        rec[17] = self.bytes as u64;
        rec[18] = u64::from(self.updates);
        rec[19] = u64::from(self.updated_slots);
        // No allocation: tests that refuse the allocator also compose.
        let mut bytes = [0u8; 24 * 8];
        for (i, v) in rec.iter().enumerate() {
            bytes[i * 8..i * 8 + 8].copy_from_slice(&v.to_le_bytes());
        }
        let _guard = LOCK.lock();
        let mut f = std::fs::OpenOptions::new().create(true).append(true).open(LOG).unwrap();
        f.write_all(&bytes).unwrap();
        result
    }
}
