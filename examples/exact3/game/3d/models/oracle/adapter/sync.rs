impl State {
    fn lookup(&self, model: Model, look: Option<&ModelLook>) -> mk::G3Progress {
        mk::g3_model_assets_index(
            &self.catalogue,
            &self.plan,
            model.0,
            look.is_some(),
            look.map_or(0, |l| l.material),
            &look.map_or_else(Default::default, ModelLook::factors),
        )
        .unwrap()
    }
    fn model_index(&self, look: &ModelLook) -> usize {
        let q = self.lookup(look.model, Some(look));
        match q.status {
            0=>q.detail as usize,
            1=>panic!("M-absent: declare the model in assets"),
            2=>panic!("M-material: name a material index in the model"),
            _=>panic!("M-factor: give finite base, metallic and roughness in 0..1 and emission in 0..60000"),
        }
    }
    fn model_rows(&self) -> (mk::G3Progress, Vec<u64>) {
        let mut rows = vec![0; self.models.len() * 2];
        let q = mk::g3_model_assets_entries(&self.catalogue, &self.plan, &mut rows).unwrap();
        (q, rows)
    }
}
impl<M: Mode> ModelAssets<M> {
    pub fn work(&self) -> [u64; 2] {
        let s = self.0.borrow();
        let row = s.work.get();
        let q = mk::g3_model_assets_work(row.batches, row.visits, 0, false).unwrap();
        [q.completed, q.remaining]
    }
    pub fn ready(&self, model: Model) -> bool {
        let s = self.0.borrow();
        let q = s.lookup(model, None);
        mk::g3_model_assets_ready(&q, s.models.get(q.detail as usize).is_some_and(|m| m.ready))
            .unwrap()
    }
    pub fn group(&self, name: &str, bound: u32) -> Result<ModelArrival<M>, Refused> {
        ModelArrival::<M>::new(
            self.clone(),
            mk::g3_model_group_id(name.as_bytes()).unwrap(),
            bound,
        )
    }
    pub fn socket(&self, model: Model, name: &str) -> Option<[f32; 16]> {
        let s = self.0.borrow();
        let q = s.lookup(model, None);
        if q.status != 0 {
            return None;
        }
        let m = &s.models[q.detail as usize];
        let mut nodes = Vec::with_capacity(m.nodes.len() * 80);
        for n in &m.nodes {
            nodes.extend(n.name.to_le_bytes());
            nodes.extend(n.parent.to_le_bytes());
            nodes.extend(n.mesh.to_le_bytes());
            for v in n.matrix {
                nodes.extend(v.to_le_bytes());
            }
        }
        let mut words = [0; 16];
        mk::g3_model_assets_socket(&nodes, name.as_bytes(), m.ready, &mut words)
            .unwrap()
            .then(|| words.map(f32::from_bits))
    }
}
impl ModelAssets {
    pub(crate) fn animation_counts(&self) -> Option<(u32, u32)> {
        let q = self.0.borrow().model_rows().0;
        (q.status == 0).then_some((q.detail, q.completed as u32))
    }
    pub(crate) fn entries(&self) -> Vec<(u64, u32)> {
        self.0
            .borrow()
            .model_rows()
            .1
            .chunks_exact(2)
            .map(|r| (r[0], r[1] as u32))
            .collect()
    }
}

fn drawn_slot(class: u64) -> usize {
    mk::g3_model_drawn_slot(class, 0).unwrap() as usize / 2
}
fn winding(words: [u32; 2]) -> usize {
    mk::g3_model_drawn_slot(0, words[1]).unwrap() as usize
}

fn count(a: &Attached<()>, old: Option<u64>, new: Option<u64>) {
    if old == new {
        return;
    }
    let mut s = a.assets.0.borrow_mut();
    for (sort, add) in [(old, false), (new, true)] {
        let Some(sort) = sort else { continue };
        let stands = &mut s.models[((sort >> 40) & 65535) as usize].stands;
        let mut rows: Vec<_> = stands
            .iter()
            .map(|&((class, shape), n)| (class << 40) | ((shape as u64) << 32) | u64::from(n))
            .collect();
        let len = rows.len() as u32;
        rows.push(0);
        let q = mk::g3_model_stand_count(sort, add, len, &mut rows).unwrap();
        assert_eq!(q.status, 0, "a stand-in counted");
        stands.clear();
        stands.extend(
            rows[..q.detail as usize]
                .iter()
                .map(|&v| ((v >> 40, ((v >> 32) & 255) as usize), v as u32)),
        );
    }
}

fn sync_parts(
    a: &Attached<()>,
    changes: &Changes<'_>,
    out: &mut Records<'_>,
    rule: PoseOrder,
    stand: &mut StandIns,
) {
    let mut s = a.assets.0.borrow_mut();
    let stand_part = [STAND_PART, SPOT_PART][usize::from(a.seeded(SolidsFault::StandInOnSpot))];
    let mut delta = mk::g3_model_work_new().unwrap();
    for (owner, look) in changes.of::<ModelLook>() {
        assert!(mk::g3_model_work_note(&mut delta, 1, 1).unwrap());
        let had = out.record(owner, 1);
        let previous = had.map_or(u32::MAX, |h| h.words[1] & SHAPE);
        if let Some(h) = had {
            assert!(mk::g3_model_drawn(
                h.sort >> 56,
                h.words[1],
                false,
                s.models[previous as usize].drawn.as_flattened_mut()
            )
            .unwrap());
        }
        let own = had
            .filter(|h| h.words[1] & OWN != 0)
            .and_then(|h| h.payload);
        let next = look.map(|look| s.model_index(look));
        let solid = look.and_then(|l| l.stand_in.as_ref());
        let q = mk::g3_models_sync(
            previous,
            next.map_or(u32::MAX, |i| i as u32),
            next.is_some_and(|i| s.models[i].ready),
            out.record(owner, stand_part).is_some(),
            solid.is_some(),
            solid.map_or(0, |v| v.shape.0),
            look.is_none_or(|l| l.casts_shadows()),
            own.is_some(),
            look.is_some_and(|l| l.factors().mask != 0 || l.has_effects()),
            a.seeded(SolidsFault::StoodWithoutStandIn),
        )
        .unwrap();
        let i = next.unwrap_or(0);
        assert_eq!(q.status,0,"M-stand: a stand-in names shape {:?} of model {i}: give one of the first 256 shapes, under 65,536 models",solid.map(|s|s.shape.0));
        if q.detail & 4 != 0 {
            for part in 0..s.models[previous as usize].payloads.len() {
                out.remove(owner, part as u32 + 1);
            }
        }
        if q.detail & 3 != 0 {
            let stand_in = if q.detail & 1 != 0 {
                solid.cloned()
            } else {
                None
            };
            stand.push((owner.clone(), stand_in, q.completed));
        }
        if q.detail & 64 != 0 {
            let look = look.unwrap();
            let payload = match q.detail & 24 {
                8 => Some(out.payload(&look.pack_override(None))),
                16 => {
                    let p = own.unwrap();
                    out.update_payload(p, &look.pack_override(None));
                    Some(p)
                }
                _ => None,
            };
            let class = q.remaining;
            let tie = match owner {
                Owner::Entity(e) => e.index,
                Owner::Instance { .. } => u32::MAX,
            };
            let pose = changes.pose(owner);
            let turned = rule(CLASS << 56, &pose) >> 56 & MIRRORED != 0;
            let State {
                models, culling, ..
            } = &mut *s;
            let m = &mut models[i];
            assert!(mk::g3_model_drawn(
                class,
                u32::from(turned) << 30,
                true,
                m.drawn.as_flattened_mut()
            )
            .unwrap());
            for (part, &shared) in m.payloads.iter().enumerate() {
                let req = mk::g3_model_part(
                    class,
                    i as u32,
                    m.first,
                    part as u32,
                    tie,
                    shared.index(),
                    payload.is_some(),
                    turned,
                )
                .unwrap();
                assert_eq!(req.status, 0);
                let draw = Draw::new(rule(req.completed, &pose))
                    .payload(payload.unwrap_or(shared))
                    .words([req.remaining as u32, (req.remaining >> 32) as u32])
                    .ordered_by_pose(true);
                let at = (owner, req.detail);
                let old = out.record(owner, req.detail);
                let index = (req.completed >> 32) as u32 & SHAPE;
                if let Some(bounds) = culling {
                    bounds.put(out, at, index, pose, draw, old);
                } else {
                    ().put(out, at, index, pose, draw, old);
                }
            }
        }
        if q.detail & 32 != 0 {
            out.free_payload(own.unwrap());
        }
    }
    if !a.seeded(SolidsFault::TurnsUncounted) {
        for (owner, pose) in changes.changed_poses() {
            assert!(mk::g3_model_work_note(&mut delta, 1, 1).unwrap());
            let Some(h) = out.record(owner, 1) else {
                continue;
            };
            let turned = rule(CLASS << 56, pose) >> 56 & MIRRORED != 0;
            let q = mk::g3_model_turn(h.sort, h.words[1], turned, false).unwrap();
            if q.detail == 0 {
                continue;
            }
            let counts = s.models[q.completed as usize].drawn.as_flattened_mut();
            assert!(mk::g3_model_drawn(h.sort >> 56, h.words[1], false, counts).unwrap());
            assert!(mk::g3_model_drawn(h.sort >> 56, q.remaining as u32, true, counts).unwrap());
            out.set(
                owner,
                1,
                Draw::new(rule(h.sort, pose))
                    .payload(h.payload.unwrap())
                    .words([h.words[0], q.remaining as u32])
                    .ordered_by_pose(true),
            );
        }
    }
    let mut work = s.work.get();
    assert!(mk::g3_model_work_publish(&mut work, delta, cfg!(debug_assertions)).unwrap());
    s.work.set(work);
}
