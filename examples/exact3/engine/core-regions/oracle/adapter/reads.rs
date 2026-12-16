// The live Scope ABI exposes a mutable tree. Only the entry and return
// projections touch that tree. Cached dependencies are immutable cell ids.
fn cell_ids(cells: &BTreeSet<usize>) -> Vec<u64> {
    cells.iter().map(|&id| id as u64).collect()
}

fn replay_reads(cells: &mut BTreeSet<usize>, mine: &[u64]) {
    let prior = cell_ids(cells);
    let (mut a,mut b)=(prior.as_slice(),mine);
    let mut result=BTreeSet::new();
    // Leave enough room for the union without a u32 intermediate sum.
    const PAGE: usize=65536;
    let mut merged=vec![0;a.len().min(PAGE)+b.len().min(PAGE)];
    loop {
        let (left,right)=(&a[..a.len().min(PAGE)],&b[..b.len().min(PAGE)]);
        let pair=regions_k::ffi::cr_read_page(left,right).unwrap();
        let (i,j)=((pair>>32) as usize,pair as u32 as usize);
        let n=regions_k::ffi::cr_merge_reads(&left[..i],&right[..j],&mut merged).unwrap();
        result.extend(merged[..n as usize].iter().map(|&id|id as usize));
        a=&a[i..];
        b=&b[j..];
        if a.is_empty() && b.is_empty() {break}
        assert!(i+j!=0);
    }
    *cells=result;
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
