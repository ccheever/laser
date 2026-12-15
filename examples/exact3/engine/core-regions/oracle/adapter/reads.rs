// The live Scope ABI exposes a mutable tree. Only the entry and return
// projections touch that tree. Cached dependencies are immutable cell ids.
fn cell_ids(cells: &BTreeSet<usize>) -> Vec<u64> {
    cells.iter().map(|&id| id as u64).collect()
}

fn replay_reads(cells: &mut BTreeSet<usize>, mine: &[u64]) {
    let prior = cell_ids(cells);
    let extra = count32(prior.len()).expect("prior reads exceed K capacity");
    let size = extent(mine.len(), 1, extra).expect("merged reads exceed K capacity");
    let mut merged = vec![0; size as usize];
    let n = regions_k::ffi::cr_merge_reads(&prior, mine, &mut merged).unwrap();
    *cells = merged[..n as usize].iter().map(|&id| id as usize).collect();
}

fn finish_reads(
    prior: Option<BTreeSet<usize>>,
    active: Option<&mut BTreeSet<usize>>,
    succeeded: bool,
) -> (BTreeSet<usize>, bool) {
    let op = regions_k::ffi::cr_read_reply(prior.is_some(), active.is_some(), succeeded).unwrap();
    let mut mine = BTreeSet::new();
    if op & 1 != 0 {
        let cells = active.unwrap();
        mine = core::mem::replace(cells, prior.unwrap());
        replay_reads(cells, &cell_ids(&mine));
    }
    (mine, op & 2 != 0)
}
