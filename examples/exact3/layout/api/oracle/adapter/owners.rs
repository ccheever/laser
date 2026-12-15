// No Rust key objects or entry callbacks. K stores each exact FragmentId
// in the directory and keeps the count belonging to its token.
#[derive(Default)]
pub struct FragmentOwners {
    buckets: Vec<u64>,
    meta: Vec<u64>,
    counts: Vec<u64>,
}

impl FragmentOwners {
    fn change(&mut self, id: crate::FragmentId, add: bool) -> usize {
        loop {
            let mut answer = [0];
            match layout_k::la_owners_change(
                &mut self.buckets,
                &mut self.meta,
                &mut self.counts,
                id.0,
                add,
                usize::MAX as u64,
                &mut answer,
            )
            .unwrap()
            {
                0 => return usize::try_from(answer[0]).unwrap(),
                1 => {
                    let n = answer[0] as usize;
                    let mut fresh = alloc::vec![0; 4 * n];
                    self.meta.resize(3 * (n + 1), 0);
                    self.counts.resize(n + 1, 0);
                    assert_eq!(layout_k::la_map_rebuild(&mut fresh, &self.meta).unwrap(), 0);
                    self.buckets = fresh;
                }
                _ => panic!("K fragment count limit"),
            }
        }
    }
    pub fn hold(&mut self, id: crate::FragmentId) {
        self.change(id, true);
    }
    pub fn take(&mut self, id: crate::FragmentId) -> usize {
        self.change(id, false)
    }
    pub fn entries(&self) -> impl Iterator<Item = (crate::FragmentId, usize)> + '_ {
        let mut after = 0;
        core::iter::from_fn(move || {
            let mut row = [0; 2];
            after = layout_k::la_owners_next(&self.meta, &self.counts, after, &mut row).unwrap();
            assert_ne!(after, u32::MAX);
            (after != 0).then(|| {
                (
                    crate::FragmentId(row[0] as u32),
                    usize::try_from(row[1]).unwrap(),
                )
            })
        })
    }
}
