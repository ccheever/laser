pub(crate) fn propagate(w: &mut World, since: Revision) {
    #[cfg(test)]
    if w.hier.old {
        return old_step::propagate(w, since);
    }
    let decide = |tested, marked| {
        k::gc_tree_propagate(
            since.0,
            flags(&w.hier),
            w.store.work().fault(Fault::PropagateEveryPose),
            !w.hier.reparented.is_empty(),
            w.store.own_pages::<Links>() != 0,
            w.store.own_pages::<WorldPose>() != 0,
            tested,
            marked,
        )
        .unwrap()
    };
    let mut mode = decide(false, false);
    if mode.action == 3 {
        mode = decide(
            true,
            w.store
                .column_any_marked(w.store.slot::<Transform>(), since),
        );
    }
    if mode.action == 0 {
        #[cfg(debug_assertions)]
        copy::seeded_exit(w, since);
        return;
    }
    let mut s = std::mem::take(&mut w.hier.scratch);
    s.moved.clear();
    s.moved.extend(w.hier.reparented.drain(..).map(|e| e.index));
    s.sort
        .sorted(&mut s.moved, w.hier.fault(HierFault::AllocateSort));
    collect(w, Revision(mode.since), mode.action == 2, &mut s.left);
    if !s.left.is_empty() || !s.moved.is_empty() {
        union(&s.left, &s.moved, &mut s.set);
        roots(w, &s.set, true, &mut s.found);
        for &(root, above) in &s.found.roots {
            let frame = if w.hier.fault(HierFault::RecomposeChain) {
                links(w, root)
                    .parent
                    .map_or(ROOT, |p| frame_now(w, p, &mut s.chain))
            } else {
                Frame::stored(w, above)
            };
            walk(w, root, frame, &mut s.path, &mut s.written);
        }
        w.store
            .work()
            .add(Count::RowsPropagated, s.written.len() as u64);
        for row in s.written.drain(..) {
            write(w, row);
        }
        place(w, &s.set, &s.found.roots, &s.moved, &mut s.left);
    }
    w.hier.scratch = s;
}

pub(crate) fn apply_breaks(w: &mut World, epochs: &mut Epochs) {
    let mut s = std::mem::take(&mut w.hier.scratch);
    s.set.clear();
    s.set.extend(
        w.hier
            .breaks
            .get_mut()
            .drain(..)
            .filter(|e| w.store.alive(*e))
            .map(|e| e.index),
    );
    let plan = k::gc_tree_apply_breaks(epochs.serial, !s.set.is_empty(), flags(&w.hier)).unwrap();
    epochs.serial = plan.serial;
    if !s.set.is_empty() {
        s.sort
            .sorted(&mut s.set, w.hier.fault(HierFault::AllocateSort));
        if plan.reduce != 0 {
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
        for &(root, _) in &s.found.roots {
            let mut at = Some(root);
            while let Some(x) = at {
                w.hier.count(|c| c.broken += 1);
                epochs.set(x, plan.serial);
                epochs.pending.push(w.breaks.get_mut(), x);
                at = if plan.descend != 0 {
                    after(w, x, root)
                } else {
                    None
                };
            }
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
        w.store.despawn(entity(id).unwrap());
    }
    true
}
