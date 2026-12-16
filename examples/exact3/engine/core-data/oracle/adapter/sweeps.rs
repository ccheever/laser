use super::*;
pub(super) fn order<'a, const S: bool, const C: bool, const M: bool, const P: bool>(
    data: &Data<S, C, M, P>,
    plan: &Plan,
    edits: &mut [(usize, Box<Edit>)],
    roots: &dyn Fn(usize) -> Option<RootReads<'a>>,
) {
    let word = |n: usize| u32::try_from(n).unwrap();
    let mut candidates=Vec::new();
    for (_,e) in edits.iter() {
        candidates.extend([e.live.by_id.len() as u64, e.live.ordinals.len() as u64,
                           e.live.join_reads.len() as u64]);
        candidates.extend(e.live.join_reads.iter().map(|&c| c as u64));
    }
    if !crate::k::cd_need_roots(&candidates,data.local_slots as u64).unwrap() {
        return;
    }
    let bindings: Vec<_> = data.resources.iter().map(|r| word(r.binding)).collect();
    let pages: Vec<_> = plan
        .resource_pages
        .iter()
        .filter(|_| P)
        .map(|r| r.resource.0)
        .collect();
    let failures: Vec<_> = data.failure_readers.iter().copied().map(word).collect();
    let mut ids: Vec<_> = edits.iter().map(|(i, _)| word(*i)).collect();
    let directory=|keys:&[u32]| {
        let mut d=crate::Directory::default();
        assert!(d.0.get_mut().bind_plan(0,keys,&[],&[],false).unwrap());
        d
    };
    let resources=directory(&bindings);
    let drafts=directory(&ids);
    let mut current=ids.clone();
    let mut table = vec![];
    let mut cells = vec![];
    for (binding, row) in (0..).map_while(roots).enumerate() {
        let (cell, index) = row.derive.unwrap_or_default();
        let first = word(cells.len());
        cells.extend(row.cells.iter().copied().map(word));
        let join = word(cells.len());
        let mut entry = [
            0,
            word(index),
            word(cell),
            first,
            join - first,
            join,
            0,
            row.after_alias as u32,
            u32::MAX,
            u32::MAX,
        ];
        if let Some(id) = resources.signature(word(binding)) {
            entry[0] = 1;
            entry[1] = word(id);
            if let Some(f) = data.resources[id].family() {
                let live = drafts.signature(word(id)).map_or(&f.live, |n| &edits[n].1.live);
                cells.extend(live.join_reads.iter().copied().map(word));
                entry[6] = word(cells.len()) - join;
                entry[8] = word(live.by_id.len());
                entry[9] = word(live.ordinals.len());
            }
        }
        table.extend(entry);
    }
    assert!(crate::k::cd_order(
        &table,
        &bindings,
        &pages,
        &failures,
        &cells,
        word(data.local_slots),
        word(plan.mutations.len()),
        &mut ids
    )
    .unwrap());
    assert!(crate::k::cd_sweep_swaps(&mut current,&mut ids).unwrap());
    for (i, from) in ids.into_iter().enumerate() {
        edits.swap(i,from as usize);
    }
}
