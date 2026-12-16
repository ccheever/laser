// Host handles issued by core and render-core cannot be manufactured from indices.
type Resource = (Owner, exact_game_render_core::PayloadId);

#[derive(Default)]
struct Views(std::cell::RefCell<Native>);

impl Views {
    #[cfg(test)]
    fn len(&self) -> usize {
        self.0.borrow_mut().0.view_count(0).unwrap() as usize
    }
    #[cfg(test)]
    fn is_empty(&self) -> bool {
        self.len() == 0
    }
    fn mode(&self, lit: bool) -> u32 {
        self.0.borrow_mut().0.mode(0, lit).unwrap()
    }
    fn contains_key(&self, view: u32) -> bool {
        self.0.borrow_mut().0.contains(0, view).unwrap()
    }
    fn entry(&self, view: u32, order: u32) -> Option<usize> {
        self.0
            .borrow_mut()
            .0
            .entry_at(0, view, order)
            .unwrap()
            .checked_sub(1)
            .map(|n| n as usize)
    }
}

fn release(resources: &mut [Option<Resource>], ids: [u32; 2], out: &mut Records<'_>, free: bool) {
    let (owner, payload) = resources[ids[1] as usize].take().unwrap();
    out.remove(&owner, ids[0]);
    if free {
        out.free_payload(payload);
    }
}

fn allocate(
    resources: &mut Vec<Option<Resource>>,
    out: &mut Records<'_>,
    owner: Owner,
    bytes: &[u8],
) -> u32 {
    let payload = out.payload(bytes);
    let id = payload.index();
    if resources.len() <= id as usize {
        resources.resize(id as usize + 1, None);
    }
    assert!(resources[id as usize].replace((owner, payload)).is_none());
    id
}

impl Post {
    fn sync_with<const LIT: bool>(&mut self, changes: &Changes<'_>, out: &mut Records<'_>) {
        let Some(view) = out.view().map(|v| v.0) else {
            return;
        };
        let invalidate = !self.seeded_with(PostSeed::DepthRequirementIgnored);
        let kept = !self.seeded_with(PostSeed::TransfersDropped);
        let free = !self.seeded_with(PostSeed::PayloadFreeSkipped);
        let s = &mut self.views.0.get_mut().0;
        let mut ids = [0; 2];
        let mut packet = [0; PAYLOAD_BYTES];
        match s.begin(0, view, changes.tick().0).unwrap() {
            0 => (),
            1 => {
                let mut cursor = 0;
                loop {
                    cursor = s.settle(0, view, cursor, &mut packet, &mut ids).unwrap();
                    if cursor == 0 {
                        break;
                    }
                    out.update_payload(
                        self.resources[ids[0] as usize].as_ref().unwrap().1,
                        &packet,
                    );
                }
            }
            2 => {
                while s.drain(0, view, &mut ids).unwrap() {
                    release(&mut self.resources, ids, out, free);
                }
                assert!(s.finish(0, view).unwrap());
                return;
            }
            _ => panic!("post view storage"),
        }
        for change in changes.ordered() {
            let (owner, look) = change.key();
            let Some(entry) = s.lookup(0, look).unwrap().checked_sub(1) else {
                continue;
            };
            let ordinal = owner
                .ordered_ordinal("exact.post")
                .expect("post declarations use the ordered channel");
            if let Some(mut bytes) =
                self.entries[entry as usize].bytes(&change, changes.starts_over())
            {
                let slot = s.change(0, view, ordinal, entry, kept, &mut bytes).unwrap();
                if slot != 0 {
                    out.update_payload(
                        self.resources[usize::try_from(slot - 1).expect("post slot")].as_ref().unwrap().1,
                        &bytes,
                    );
                } else {
                    let id = allocate(&mut self.resources, out, owner.clone(), &bytes);
                    assert!(s
                        .put(0, view, ordinal, entry, id, invalidate, &bytes)
                        .unwrap());
                }
            } else if let Some(id) = s
                .erase(0, view, ordinal, entry, invalidate)
                .unwrap()
                .checked_sub(1)
            {
                release(&mut self.resources, [entry, u32::try_from(id).expect("post id")], out, true);
            }
        }
        if !s.dirty(0, view).unwrap() {
            return;
        }
        if LIT && self.lit {
            let entry = s.lookup(0, ToneMap::ID).unwrap() - 1;
            match s.automatic(0, view, entry).unwrap() {
                1 => {
                    let bytes = encoded(
                        &self.entries[entry as usize].snippet,
                        &ToneMap::default(),
                        &ToneMap::default(),
                    );
                    let owner = Owner::Instance {
                        scope: (u32::MAX, u32::MAX),
                        key: b"\x0a\0\0\0exact.post\xff\xff\xff\xff".as_slice().into(),
                    };
                    let id = allocate(&mut self.resources, out, owner, &bytes);
                    assert!(s
                        .put(0, view, u32::MAX, entry, id, invalidate, &bytes)
                        .unwrap());
                }
                2 => {
                    let id = s.erase(0, view, u32::MAX, entry, invalidate).unwrap() - 1;
                    release(&mut self.resources, [entry, u32::try_from(id).expect("post id")], out, true);
                }
                _ => (),
            }
        }
        let mut order = 0;
        while s.publish(0, view, order, &mut packet, &mut ids).unwrap() {
            let (owner, payload) = self.resources[ids[1] as usize].as_ref().unwrap();
            out.update_payload(*payload, &packet);
            out.set(
                owner,
                ids[0],
                Draw::new(order.into()).payload(*payload).words([ids[0], 0]),
            );
            order += 1;
        }
    }
}
