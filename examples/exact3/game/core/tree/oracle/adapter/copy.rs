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
    let mut pages = t.marked_words(since.0);
    while let Some((page, words, _)) = pages.next() {
        let mut word = 0;
        let mut answer = None;
        loop {
            let (relation, pose, matrix) = answer.unwrap_or_default();
            let step = k::gc_tree_scan(
                page as u64,
                l.pages() as u64,
                p.pages() as u64,
                m.pages() as u64,
                u32::try_from(rows).expect("tree count exceeds u32"),
                word,
                &words,
                all,
                answer.is_some(),
                relation,
                pose,
                matrix,
                &mut ids,
            )
            .unwrap();
            let i = step.word as usize;
            match step.request {
                0 => return,
                1 => break,
                2 => {
                    answer = Some((
                        l.page_word(page, i),
                        p.page_word(page, i),
                        m.page_word(page, i),
                    ))
                }
                3 => {
                    out.extend_from_slice(&ids[..step.count as usize]);
                    word = step.word;
                    answer = None;
                }
                _ => panic!("invalid marked page loan"),
            }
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
    let (mut at, mut r, mut m) = (0, 0, 0);
    let mut row: Option<Option<Entity>> = None;
    loop {
        let e = row.flatten();
        let step = k::gc_tree_placement(
            set,
            ids,
            moved,
            at,
            r,
            m,
            row.is_some(),
            e.is_some(),
            e.is_some_and(|x| links(w, x).parent.is_some()),
            e.is_some_and(|x| w.store.has::<InHierarchy>(x)),
            flags(&w.hier),
        )
        .unwrap();
        match step.request {
            0 => return,
            1 => {
                row = Some(w.store.at(step.index));
                continue;
            }
            2 => {}
            3 => w.store.insert(e.unwrap(), InHierarchy),
            4 => drop(w.store.remove::<InHierarchy>(e.unwrap())),
            _ => unreachable!(),
        }
        w.hier.count(|c| {
            c.merged += step.merged;
            c.searches += step.searches as u64;
            c.placed += step.placed;
        });
        (at, r, m) = (step.at, step.roots_at, step.moved_at);
        row = None;
    }
}

pub(crate) fn union(a: &[u32], b: &[u32], out: &mut Vec<u32>) -> u64 {
    out.resize(a.len() + b.len(), 0);
    let r = k::gc_tree_union(a, b, out).unwrap();
    assert_eq!(r.status, 0);
    out.truncate(r.count as usize);
    r.comparisons
}
