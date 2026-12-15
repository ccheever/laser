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
            u32::try_from(reg.page_rows).unwrap(),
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
            u32::try_from(reg.page_rows).unwrap(),
        )
        .unwrap();
        let since = Revision(self.state.baseline);
        let dirty = (desc.full == 0).then(|| store.dirty_saved_pages(&schema.saved, since));
        let dirty_slots: Vec<u32> = dirty
            .iter()
            .flat_map(|d| {
                d.columns
                    .iter()
                    .map(|(slot, _)| u32::try_from(*slot).unwrap())
            })
            .collect();
        let mut op = gc::gc_archives_capture(
            &desc,
            schema.saved.len().try_into().unwrap(),
            schema.resources_by_id.len().try_into().unwrap(),
            schema.capabilities_by_name.len().try_into().unwrap(),
            !schema.content.is_empty(),
        )
        .unwrap();
        assert_ne!(op.request, 5, "autosave table length exceeds u32");
        let mut entries = vec![0; op.entries as usize];
        let mut parts = vec![0; op.parts as usize];
        let mut pages = Vec::new();
        let mut data = Writer::new();
        (sim.calls.args_shape)().encode(&mut data);
        let shape = offset(&data);
        let mut small = Writer::new();
        let cols = store.columns();
        let (gens, alive) = store.allocator_pages();
        let mut raw = Writer::new();
        let mut changed: Option<&[usize]> = None;
        let mut digest = 0;
        while op.request != 0 {
            let row = op.row as usize;
            let index = op.index as usize;
            let start = offset(&data);
            raw.clear();
            match op.request {
                1 => {
                    let (id, count, marks) = match row {
                        0 => (0, gens, dirty.as_ref().map(|d| d.generations.as_slice())),
                        1 => (0, alive, dirty.as_ref().map(|d| d.alive.as_slice())),
                        _ => {
                            let slot = schema.saved[row - 2];
                            let col = &cols[slot];
                            if let Some(shape) = col.kind().shape() {
                                shape.encode(&mut data);
                            }
                            let marks = dirty.as_ref().map(|d| {
                                let key =
                                    gc::gc_archives_dirty(&dirty_slots, slot.try_into().unwrap())
                                        .unwrap();
                                d.columns
                                    .get(key as usize)
                                    .map_or(&[][..], |(_, p)| p.as_slice())
                            });
                            (col.kind().id(), col.pages(), marks)
                        }
                    };
                    changed = marks;
                    op = gc::gc_archives_group(
                        &op,
                        id,
                        start,
                        offset(&data),
                        marks.map_or(count, <[usize]>::len).try_into().unwrap(),
                        &mut entries,
                    )
                    .unwrap();
                    if op.request == 6 {
                        panic!("a saved column");
                    }
                }
                2 => {
                    let page = changed.map_or(index, |p| p[index]);
                    let present = match row {
                        0 => store.encode_generations_span(page, &mut raw, loc),
                        1 => store.encode_alive_span(page, &mut raw, loc),
                        _ => cols[schema.saved[row - 2]].encode_span(page, &mut raw, loc),
                    };
                    pages.resize(op.used.saturating_add(4) as usize, 0);
                    op = gc::gc_archives_page(
                        &op,
                        page.try_into().unwrap(),
                        start,
                        offset(&raw),
                        present,
                        &mut entries,
                        &mut pages,
                    )
                    .unwrap();
                    assert_ne!(op.request, 5, "autosave page offsets exceed u32");
                    if present {
                        desc = gc::gc_archives_count_span(&desc, raw.as_bytes(), row >= 2).unwrap();
                        data.raw(raw.as_bytes());
                    }
                }
                3 => {
                    let slot = schema.resources_by_id[row - 2 - op.columns as usize];
                    let res = &schema.resources[slot];
                    let kind = gc::gc_archives_resource(
                        schema.content.contains(&slot),
                        w.resources.bytes_in_save(),
                        op.full != 0,
                        op.full == 0 && w.resources.marked(slot, since),
                        w.resources.is_present(slot),
                    )
                    .unwrap();
                    let value = match kind {
                        0 => (reg.content_ops().digest)(&w.resources, slot),
                        _ => {
                            (res.shape)().encode(&mut data);
                            0
                        }
                    };
                    let payload = offset(&data);
                    if kind == 2 {
                        w.resources.encode(slot, &mut raw);
                        desc = gc::gc_archives_count_span(&desc, raw.as_bytes(), false).unwrap();
                        data.raw(raw.as_bytes());
                    }
                    op = gc::gc_archives_resource_reply(
                        &op,
                        res.id,
                        value,
                        kind,
                        start,
                        payload,
                        offset(&data),
                        &mut entries,
                    )
                    .unwrap();
                }
                4 => {
                    match index {
                        0 => (sim.calls.encode_args)(&*sim.args, &mut raw),
                        1 => (sim.calls.encode_args)(&*sim.content_args, &mut raw),
                        2 => sim
                            .pending()
                            .write(&sim.input.moves, &sim.input.anchors, &mut raw),
                        3 => w.outbox.borrow().messages.encode(&mut raw),
                        4 => {
                            let outbox = w.outbox.borrow();
                            outbox.cues.encode(&mut raw);
                            digest = outbox.digest;
                        }
                        _ => {
                            let cap = &w.capabilities[schema.capabilities_by_name[(index - 5) / 2]];
                            if index % 2 == 1 {
                                raw.raw(cap.name().as_bytes());
                            } else {
                                cap.save(&mut raw);
                            }
                        }
                    }
                    small.raw(raw.as_bytes());
                    op = gc::gc_archives_part(&op, offset(&small), &mut parts).unwrap();
                }
                _ => unreachable!(),
            }
        }
        pages.truncate(op.used as usize);
        let mut meta = [0; 10];
        assert!(gc::gc_archives_metadata(
            &op,
            sim.identity.logic,
            sim.identity.content,
            reg.hz as u64,
            w.tick,
            w.seed,
            store.allocator_len() as u64,
            sim.hash(),
            shape,
            offset(&data),
            &mut meta
        )
        .unwrap());
        let mut dst = vec![0; small.as_bytes().len() + parts.len() * 4 + 16];
        let n = gc::gc_archives_small(small.as_bytes(), &parts, op.content != 0, digest, &mut dst)
            .unwrap();
        record(|w| {
            w.push(2);
            w.push(u8::from(op.content != 0));
            w.extend(digest.to_le_bytes());
            bytes(w, small.as_bytes());
            words32(w, &parts);
            bytes(w, &dst[..n as usize]);
        });
        data.raw(&dst[..n as usize]);
        AutosaveDelta {
            desc,
            meta,
            entries,
            pages,
            data: data.into_bytes(),
        }
    }
}

// Test evidence only. With GC_AR_WRITES set, each successful small-section
// and root write appends its K inputs and results, so the K replay can redo
// the call and compare with what the store received. Unset, nothing is kept.
pub(super) fn record(fill: impl FnOnce(&mut Vec<u8>)) {
    let Some(path) = std::env::var_os("GC_AR_WRITES") else {
        return;
    };
    let mut w = Vec::new();
    fill(&mut w);
    let mut f = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .unwrap();
    std::io::Write::write_all(&mut f, &u32::try_from(w.len()).unwrap().to_le_bytes()).unwrap();
    std::io::Write::write_all(&mut f, &w).unwrap();
}
pub(super) fn bytes(w: &mut Vec<u8>, v: &[u8]) {
    w.extend(u32::try_from(v.len()).unwrap().to_le_bytes());
    w.extend(v);
}
pub(super) fn words32(w: &mut Vec<u8>, v: &[u32]) {
    w.extend(u32::try_from(v.len()).unwrap().to_le_bytes());
    v.iter().for_each(|x| w.extend(x.to_le_bytes()));
}
pub(super) fn words64(w: &mut Vec<u8>, v: &[u64]) {
    w.extend(u32::try_from(v.len()).unwrap().to_le_bytes());
    v.iter().for_each(|x| w.extend(x.to_le_bytes()));
}
