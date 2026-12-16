// Tree supplies immutable links and walked frames. For the three known
// core types the K column replaces the stored rebuild callback.
pub(crate) fn schema_rebuild(w: &mut World, slot: usize, id: u64) -> bool {
    let body = if id == WorldPose::ID {
        4
    } else if id == WorldMatrix::ID {
        5
    } else if id == InHierarchy::ID {
        3
    } else {
        return false;
    };
    w.store.clear(slot);
    let mut src = Vec::new();
    let mut rows = Vec::new();
    let pack = |e: Entity| u64::from(e.index) | (u64::from(e.generation) << 32);
    if body == 3 {
        for (e, link) in w.store.query::<&Links>().iter() {
            src.extend([pack(e), u64::from(link.parent.is_some()) << 1, 0]);
        }
    } else {
        let roots: Vec<Entity> = w
            .store
            .query::<&Links>()
            .iter()
            .filter_map(|(e, l)| (l.parent.is_none() && l.first.is_some()).then_some(e))
            .collect();
        let mut path = Vec::new();
        for root in roots {
            walk(w, root, ROOT, &mut path, &mut rows);
        }
        let flat = w.hier.fault(HierFault::RebuildFlat);
        for (i, (e, frame, parented)) in rows.iter_mut().enumerate() {
            if flat && *parented && frame.is_some() {
                *frame = Some(ROOT.child(local(w, *e), &w.hier, true));
            }
            let flags = (u64::from(*parented) << 1)
                | (u64::from(frame.is_some()) << 2)
                | (u64::from(frame.and_then(|f| f.matrix).is_some()) << 3);
            src.extend([pack(*e), flags, i as u64]);
        }
    }
    let mut dst = vec![0; src.len() / 3 * 2];
    let count = crate::gc::gc_schema_rebuild(body, &src, &mut dst).unwrap() as usize;
    for cell in dst[..count * 2].chunks_exact(2) {
        let e = Entity {
            index: cell[0] as u32,
            generation: (cell[0] >> 32) as u32,
        };
        match body {
            3 => w.store.insert(e, InHierarchy),
            4 => w
                .store
                .insert(e, WorldPose(rows[cell[1] as usize].1.unwrap().pose)),
            _ => w.store.insert(
                e,
                WorldMatrix(rows[cell[1] as usize].1.unwrap().matrix.unwrap().columns()),
            ),
        }
    }
    true
}
