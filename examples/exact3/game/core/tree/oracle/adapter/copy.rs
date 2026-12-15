use super::{bits, entity, flags, k, links, InHierarchy, Links, WorldMatrix};
use crate::{Transform, World, WorldPose};
use exact_game_store::{Entity, Revision};

pub(super) fn collect(w: &World, since: Revision, all: bool, out: &mut Vec<u32>) {
    out.clear();
    let cols = w.store.columns();
    let t = &cols[w.store.slot::<Transform>()];
    let l = &cols[w.store.slot::<Links>()];
    let p = &cols[w.store.slot::<WorldPose>()];
    let m = &cols[w.store.slot::<WorldMatrix>()];
    let rows = t.page_rows();
    let mut ids = [0; 64];
    for (page, words, _) in t.marked_words(since.0) {
        if !k::gc_tree_page(
            page as u64,
            l.pages() as u64,
            p.pages() as u64,
            m.pages() as u64,
            all,
        )
        .unwrap()
        {
            break;
        }
        for (i, &word) in words[..rows / 64].iter().enumerate() {
            let n = k::gc_tree_collect(
                (page * rows + i * 64) as u32,
                word,
                l.page_word(page, i),
                p.page_word(page, i),
                m.page_word(page, i),
                all,
                &mut ids,
            )
            .unwrap();
            out.extend_from_slice(&ids[..n as usize]);
        }
    }
}

#[cfg(debug_assertions)]
pub(super) fn seeded_exit(w: &mut World, since: Revision) {
    let requests = k::gc_tree_seeded_exit(flags(&w.hier)).unwrap();
    if requests & 1 != 0 {
        w.store.columns()[w.store.slot::<Transform>()]
            .marked_words(since.0)
            .for_each(drop);
    }
    if requests & 2 != 0 {
        w.store
            .derive_marked::<Transform, WorldPose>(since, |_, _, _| {}, |t| WorldPose(t.0));
    }
}

pub(super) fn place(
    w: &mut World,
    set: &[u32],
    roots: &[(Entity, Option<Entity>)],
    moved: &[u32],
    ids: &mut Vec<u32>,
) {
    ids.clear();
    ids.extend(roots.iter().map(|r| r.0.index));
    let (mut r, mut m) = (0, 0);
    for &index in set {
        let e = w.store.at(index);
        let step = k::gc_tree_place(
            ids,
            moved,
            r,
            m,
            index,
            e.is_some(),
            e.is_some_and(|x| links(w, x).parent.is_some()),
            e.is_some_and(|x| w.store.has::<InHierarchy>(x)),
            flags(&w.hier),
        )
        .unwrap();
        r = step.roots_at;
        m = step.moved_at;
        w.hier.count(|c| {
            c.merged += step.merged;
            c.searches += step.searches as u64;
        });
        match step.action {
            0 => continue,
            1 => w.store.insert(e.unwrap(), InHierarchy),
            2 => drop(w.store.remove::<InHierarchy>(e.unwrap())),
            _ => unreachable!(),
        }
        w.hier.count(|c| c.placed += 1);
    }
}

pub(crate) fn union(a: &[u32], b: &[u32], out: &mut Vec<u32>) -> u64 {
    out.resize(a.len() + b.len(), 0);
    let r = k::gc_tree_union(a, b, out).unwrap();
    assert_eq!(r.status, 0);
    out.truncate(r.count as usize);
    r.comparisons
}
