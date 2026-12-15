use super::*;
use std::panic::Location;
#[derive(Clone, Debug)]
pub struct AutosaveDelta {
    pub(super) desc: gc::GcAutosaveDelta,
    pub(super) meta: [u64; 10],
    pub(super) entries: Vec<u64>,
    pub(super) pages: Vec<u32>,
    pub(super) data: Vec<u8>,
}
impl AutosaveDelta {
    pub fn captured_revision(&self) -> Revision {
        Revision(gc::gc_autosave_delta_captured_revision(&self.desc).unwrap())
    }
    pub fn spans_encoded(&self) -> u64 {
        gc::gc_autosave_delta_spans_encoded(&self.desc).unwrap()
    }
    pub fn rows_encoded(&self) -> u64 {
        gc::gc_autosave_delta_rows_encoded(&self.desc).unwrap()
    }
}
fn offset(w: &Writer) -> u32 {
    w.as_bytes().len().try_into().unwrap()
}

fn small(sim: &Sim) -> Vec<u8> {
    let world = &sim.world;
    let schema = &world.schema;
    let supplied = !schema.content.is_empty();
    let mut w = Writer::new();
    let mut parts = vec![0];
    (sim.calls.encode_args)(&*sim.args, &mut w);
    parts.push(offset(&w));
    if supplied {
        (sim.calls.encode_args)(&*sim.content_args, &mut w);
    }
    parts.push(offset(&w));
    sim.pending()
        .write(&sim.input.moves, &sim.input.anchors, &mut w);
    parts.push(offset(&w));
    let outbox = world.outbox.borrow();
    outbox.messages.encode(&mut w);
    parts.push(offset(&w));
    outbox.cues.encode(&mut w);
    parts.push(offset(&w));
    let digest = outbox.digest;
    drop(outbox);
    for &slot in &schema.capabilities_by_name {
        let cap = &world.capabilities[slot];
        let mut v = Writer::new();
        cap.save(&mut v);
        w.raw(cap.name().as_bytes());
        parts.push(offset(&w));
        w.raw(v.as_bytes());
        parts.push(offset(&w));
    }
    let mut dst = vec![0; w.as_bytes().len() + parts.len() * 4 + 16];
    let n = gc::gc_archives_small(w.as_bytes(), &parts, supplied, digest, &mut dst).unwrap();
    assert_ne!(n, u32::MAX);
    dst.truncate(n as usize);
    dst
}
impl AutosaveTracker {
    pub fn adopt_loaded_sim(&mut self, sim: &Sim) -> bool {
        let Some(root) = self.current() else {
            return false;
        };
        let w = &sim.world;
        let mut columns = Writer::new();
        for &slot in &w.schema.saved {
            let kind = w.store.columns()[slot].kind();
            columns.u64(kind.id());
            let Some(shape) = kind.shape() else {
                return false;
            };
            shape.encode(&mut columns);
        }
        let reg = &w.schema.registration;
        let ok = gc::gc_autosave_tracker_adopt_loaded_sim(
            &self.state,
            &root.b,
            &root.index,
            sim.identity.logic,
            sim.identity.content,
            reg.hz,
            reg.page_rows as u32,
            w.tick,
            w.seed,
            sim.hash(),
            columns.as_bytes(),
        )
        .unwrap();
        if ok {
            self.state = gc::gc_archives_adopt(&self.state, w.store.revision().0).unwrap();
        }
        ok
    }
    #[track_caller]
    pub fn capture_delta(&self, sim: &Sim) -> AutosaveDelta {
        sim.whole();
        let loc = Location::caller();
        let w = &sim.world;
        let schema = &w.schema;
        let store = &w.store;
        let reg = &schema.registration;
        let mut desc = gc::gc_autosave_tracker_capture_delta(
            &self.state,
            store.revision().0,
            reg.page_rows as u32,
        )
        .unwrap();
        let since = Revision(self.state.baseline);
        let dirty = (desc.full == 0).then(|| store.dirty_saved_pages(&schema.saved, since));
        let mut data = Writer::new();
        (sim.calls.args_shape)().encode(&mut data);
        let shape = offset(&data);
        let mut pages = Vec::new();
        let mut entries = Vec::new();
        let cols = store.columns();
        let (gens, alive) = store.allocator_pages();
        let mut raw = Writer::new();
        for row in 0..schema.saved.len() + 2 {
            let start = offset(&data);
            let mut id = 0;
            let (n, changed) = match row {
                0 => (gens, dirty.as_ref().map(|d| d.generations.as_slice())),
                1 => (alive, dirty.as_ref().map(|d| d.alive.as_slice())),
                _ => {
                    let slot = schema.saved[row - 2];
                    let col = &cols[slot];
                    id = col.kind().id();
                    col.kind().shape().unwrap().encode(&mut data);
                    (
                        col.pages(),
                        dirty.as_ref().map(|d| {
                            d.columns
                                .iter()
                                .find(|(s, _)| *s == slot)
                                .map_or(&[][..], |(_, p)| p.as_slice())
                        }),
                    )
                }
            };
            let size = offset(&data) - start;
            let first = pages.len();
            for i in 0..changed.map_or(n, <[usize]>::len) {
                let page = changed.map_or(i, |p| p[i]);
                raw.clear();
                let present = match row {
                    0 => store.encode_generations_span(page, &mut raw, loc),
                    1 => store.encode_alive_span(page, &mut raw, loc),
                    _ => cols[schema.saved[row - 2]].encode_span(page, &mut raw, loc),
                };
                if !present && desc.full != 0 {
                    continue;
                }
                pages.extend([page as u32, offset(&data), offset(&raw), u32::from(present)]);
                if present {
                    desc = gc::gc_archives_count_span(&desc, raw.as_bytes(), row >= 2).unwrap();
                    data.raw(raw.as_bytes());
                }
            }
            entries.extend([
                id,
                u64::from(start),
                u64::from(size),
                first as u64,
                ((pages.len() - first) / 4) as u64,
                0,
                0,
                0,
            ]);
        }
        for &slot in &schema.resources_by_id {
            let res = &schema.resources[slot];
            let class = gc::gc_archives_resource(
                schema.content.contains(&slot),
                w.resources.bytes_in_save(),
                desc.full != 0,
                desc.full == 0 && w.resources.marked(slot, since),
                w.resources.is_present(slot),
            )
            .unwrap();
            let start = offset(&data);
            if class != 0 {
                (res.shape)().encode(&mut data);
            }
            let payload = offset(&data);
            let value = match class {
                0 => (reg.content_ops().digest)(&w.resources, slot),
                2 => {
                    raw.clear();
                    w.resources.encode(slot, &mut raw);
                    desc = gc::gc_archives_count_span(&desc, raw.as_bytes(), false).unwrap();
                    data.raw(raw.as_bytes());
                    u64::from(payload)
                }
                _ => 0,
            };
            entries.extend([
                res.id,
                start as u64,
                (payload - start) as u64,
                0,
                0,
                class as u64,
                value,
                (offset(&data) - payload) as u64,
            ]);
        }
        let tail = offset(&data);
        data.raw(&small(sim));
        let meta = [
            sim.identity.logic,
            sim.identity.content,
            reg.hz as u64,
            w.tick,
            w.seed,
            store.allocator_len() as u64,
            sim.hash(),
            shape as u64,
            schema.saved.len() as u64,
            tail as u64,
        ];
        AutosaveDelta {
            desc,
            meta,
            entries,
            pages,
            data: data.into_bytes(),
        }
    }
}
