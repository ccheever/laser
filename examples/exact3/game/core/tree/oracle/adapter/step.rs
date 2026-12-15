pub(crate) fn propagate(w: &mut World, since: Revision) {
    #[cfg(test)]
    if w.hier.old {
        return old_step::propagate(w, since);
    }
    let mask = flags(&w.hier);
    let mut inputs = w.store.work().fault(Fault::PropagateEveryPose) as u32
        | ((!w.hier.reparented.is_empty() as u32) << 1)
        | (((w.store.own_pages::<Links>() != 0) as u32) << 2)
        | (((w.store.own_pages::<WorldPose>() != 0) as u32) << 3);
    let mut s = std::mem::take(&mut w.hier.scratch);
    let (mut done, mut at) = (0, 0);
    loop {
        let q = k::gc_tree_tick(
            done,
            at,
            inputs,
            u32::try_from(s.moved.len()).expect("tree count exceeds u32"),
            u32::try_from(s.left.len()).expect("tree count exceeds u32"),
            u32::try_from(s.found.roots.len()).expect("tree count exceeds u32"),
            u32::try_from(s.written.len()).expect("tree count exceeds u32"),
            since.0,
            mask,
        )
        .unwrap();
        (done, at) = (q.op, q.at);
        match q.op {
            0 => break,
            1 => {
                inputs |= (w
                    .store
                    .column_any_marked(w.store.slot::<Transform>(), Revision(q.since))
                    as u32)
                    << 4
            }
            2 => {
                #[cfg(debug_assertions)]
                copy::seeded_exit(w, Revision(q.since));
            }
            3 => {
                s.moved.clear();
                s.moved.extend(w.hier.reparented.drain(..).map(|e| e.index));
                s.sort
                    .sorted(&mut s.moved, w.hier.fault(HierFault::AllocateSort));
            }
            4 => collect(w, Revision(q.since), q.mode == 2, &mut s.left),
            5 => {
                union(&s.left, &s.moved, &mut s.set);
            }
            6 => roots(w, &s.set, true, &mut s.found),
            7 => {
                let (root, above) = s.found.roots[at as usize];
                let frame = match q.mode {
                    1 => links(w, root)
                        .parent
                        .map_or(ROOT, |p| frame_now(w, p, &mut s.chain)),
                    _ => Frame::stored(w, above),
                };
                walk(w, root, frame, &mut s.path, &mut s.written);
            }
            8 => w
                .store
                .work()
                .add(Count::RowsPropagated, s.written.len() as u64),
            9 => write(w, s.written[at as usize]),
            10 => place(w, &s.set, &s.found.roots, &s.moved, &mut s.left),
            11 => s.written.clear(),
            _ => unreachable!(),
        }
    }
    w.hier.scratch = s;
}

pub(crate) fn apply_breaks(w: &mut World, epochs: &mut Epochs) {
    let mut s = std::mem::take(&mut w.hier.scratch);
    let (mut done, mut at, mut current) = (0, 0, None);
    loop {
        let q = k::gc_tree_report(
            done,
            at,
            epochs.serial,
            u32::try_from(s.set.len()).expect("tree count exceeds u32"),
            u32::try_from(s.found.roots.len()).expect("tree count exceeds u32"),
            current.is_some(),
            flags(&w.hier),
        )
        .unwrap();
        (done, at, epochs.serial) = (q.op, q.at, q.serial);
        match q.op {
            0 => break,
            1 => {
                s.set.clear();
                s.set.extend(
                    w.hier
                        .breaks
                        .get_mut()
                        .drain(..)
                        .filter(|e| w.store.alive(*e))
                        .map(|e| e.index),
                );
            }
            2 => {
                s.sort
                    .sorted(&mut s.set, w.hier.fault(HierFault::AllocateSort));
                if q.mode == 1 {
                    roots(w, &s.set, false, &mut s.found);
                } else {
                    s.found.roots.clear();
                    s.found.roots.extend(
                        s.set
                            .iter()
                            .filter_map(|&i| w.store.at(i))
                            .map(|e| (e, None)),
                    );
                }
            }
            3 => current = Some(s.found.roots[at as usize].0),
            4 => {
                let x = current.unwrap();
                epochs.set(x, q.serial);
                epochs.pending.push(w.breaks.get_mut(), x);
                w.hier.count(|c| c.broken += 1);
            }
            5 => current = after(w, current.unwrap(), s.found.roots[at as usize].0),
            _ => unreachable!(),
        }
    }
    w.hier.scratch = s;
}
#[track_caller]
pub(crate) fn despawn(w: &mut World, e: Entity) -> bool {
    let live = w.store.alive(e);
    let mut order = vec![bits(Some(e))];
    if live {
        order.extend(w.descendants(e).map(|x| bits(Some(x))));
    }
    let n = k::gc_tree_despawn(&mut order, live, flags(&w.hier)).unwrap();
    if n == 0 {
        return false;
    }
    splice(w, e, None);
    for &id in &order[..n as usize] {
        // Every word of the order is a present handle, forged ones included.
        w.store.despawn(unpack(id));
    }
    true
}

fn tree_restore(w: &mut World, sink: u32) {
    let (mut selected, mut path, mut rows) = (Vec::new(), FrameLoans::default(), Vec::new());
    let (mut done, mut at) = (0, 0);
    let mut row: Walked = (Entity::default(), None, false);
    loop {
        let q = k::gc_tree_restore(
            done,
            at,
            sink,
            u32::try_from(selected.len()).expect("tree count exceeds u32"),
            u32::try_from(rows.len()).expect("tree count exceeds u32"),
            row.2,
            row.1.is_some(),
            row.1.is_some_and(|f| f.matrix.is_some()),
            flags(&w.hier),
        )
        .unwrap();
        (done, at) = (q.op, q.at);
        let i = at as usize;
        match q.op {
            0 => return,
            1 => selected.extend(w.store.query::<&Links>().iter().filter_map(|(e, l)| {
                let target = k::gc_tree_rebuild(
                    l.parent.is_some(),
                    l.first.is_some(),
                    false,
                    false,
                    sink == 0,
                )
                .unwrap();
                (target == if q.mode == 2 { 2 } else { 1 }).then_some(e)
            })),
            2 => walk(w, selected[i], ROOT, &mut path, &mut rows),
            3 => row = rows[i],
            4 => row.1 = Some(ROOT.child(local(w, row.0), &w.hier, true)),
            5 => match q.mode {
                6 => w.store.insert(row.0, WorldPose(row.1.unwrap().pose)),
                10 => w
                    .store
                    .insert(row.0, WorldMatrix(row.1.unwrap().matrix.unwrap().columns())),
                _ => unreachable!(),
            },
            6 => w.store.insert(selected[i], InHierarchy),
            _ => unreachable!(),
        }
    }
}

pub(crate) fn changed_subtrees(w: &World, since: Revision) -> Vec<Entity> {
    let marks = marks(w, &w.key);
    let (mut set, mut poses, mut placed) = (Vec::new(), Vec::new(), Vec::new());
    let mut done = 0;
    loop {
        done = k::gc_tree_feed(done, flags(&w.hier)).unwrap();
        match done {
            1 => set.extend(marks.changed::<WorldPose>(since).map(|e| e.index)),
            2 => poses.extend(marks.marked::<WorldPose>(since)),
            3 => placed.extend(marks.marked::<InHierarchy>(since)),
            4 => {
                union(&poses, &placed, &mut set);
            }
            5 => return set.iter().filter_map(|i| w.store.at(*i)).collect(),
            6 => {
                let mut found = Found::default();
                roots(w, &set, false, &mut found);
                return found.roots.into_iter().map(|(e, _)| e).collect();
            }
            _ => unreachable!(),
        }
    }
}
