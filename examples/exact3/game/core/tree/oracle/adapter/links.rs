use crate::tree_abi as k;

fn bits(e: Option<Entity>) -> u64 {
    e.map_or(u64::MAX, |v| v.index as u64 | (v.generation as u64) << 32)
}

fn unpack(id: u64) -> Entity {
    Entity {
        index: id as u32,
        generation: (id >> 32) as u32,
    }
}

fn entity(id: u64) -> Option<Entity> {
    (id != u64::MAX).then_some(unpack(id))
}

/// Presence travels beside the bits: a forged all-ones handle has the
/// sentinel's bits but is present.
fn some(e: Option<Entity>) -> u32 {
    e.is_some() as u32
}

fn opt(id: u64, present: u32) -> Option<Entity> {
    (present & 1 != 0).then_some(unpack(id))
}

fn flags(_h: &Hier) -> u64 {
    #[cfg(debug_assertions)]
    return _h.faults.get();
    #[cfg(not(debug_assertions))]
    0
}

fn fields(l: Links) -> [Option<Entity>; 5] {
    [l.parent, l.prev, l.next, l.first, l.last]
}

fn publish(w: &mut World, e: Entity, old: Links, after: Links) {
    match k::gc_world_forge_links(
        &fields(old).map(bits),
        &fields(after).map(bits),
        presence(old),
        presence(after),
    )
    .unwrap()
    {
        0 => {}
        1 => drop(w.store.remove::<Links>(e)),
        2 => w.store.insert(e, after),
        _ => unreachable!(),
    }
}

fn presence(l: Links) -> u32 {
    fields(l)
        .iter()
        .enumerate()
        .fold(0, |mask, (i, e)| mask | (some(*e) << i))
}

fn splice(w: &mut World, child: Entity, parent: Option<Entity>) {
    let c = links(w, child);
    let last = parent.and_then(|e| links(w, e).last);
    let mask = some(c.parent) | some(c.prev) << 1 | some(c.next) << 2 | some(parent) << 3 | some(last) << 4;
    for i in 0..6 {
        let p = k::gc_tree_patch(
            i,
            bits(Some(child)),
            bits(c.parent),
            bits(c.prev),
            bits(c.next),
            bits(parent),
            bits(last),
            mask,
            w.hier.fault(HierFault::DetachKeepsLast),
        )
        .unwrap();
        if let Some(e) = opt(p.entity, p.some) {
            let old = links(w, e);
            let [a, b, c, d, f] = fields(old).map(bits);
            let r = k::gc_tree_links(a, b, c, d, f, presence(old), p.field, p.value, p.prev, p.some >> 1).unwrap();
            publish(
                w,
                e,
                old,
                Links {
                    parent: opt(r.parent, r.some),
                    prev: opt(r.prev, r.some >> 1),
                    next: opt(r.next, r.some >> 2),
                    first: opt(r.first, r.some >> 3),
                    last: opt(r.last, r.some >> 4),
                },
            );
        }
    }
}

fn after(w: &World, x: Entity, top: Entity) -> Option<Entity> {
    let mut at = x;
    let mut climbing = false;
    loop {
        let l = links(w, at);
        let step = k::gc_world_descendants(
            bits(Some(top)),
            bits(Some(at)),
            bits(l.parent),
            bits(l.next),
            bits(l.first),
            some(l.parent) | some(l.next) << 1 | some(l.first) << 2,
            climbing,
        )
        .unwrap();
        match opt(step.climb, step.some >> 1) {
            Some(up) => {
                at = up;
                climbing = true;
            }
            None => return opt(step.value, step.some),
        }
    }
}

fn message(
    f: &mut fmt::Formatter<'_>,
    code: u32,
    c: Option<Entity>,
    p: Option<Entity>,
) -> fmt::Result {
    let mut dst = [0; 256];
    let len = k::gc_tree_message(code, bits(c), bits(p), &mut dst).unwrap();
    f.write_str(std::str::from_utf8(&dst[..len as usize]).unwrap())
}
