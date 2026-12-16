// Persistent numeric storage for K's ordered index. The view is built
// lazily and only borrowed until the next mutable insertion.
#[derive(Default)]
pub(crate) struct OverlayIndex {
    index: Vec<u64>,
    count: usize,
    view: core::cell::OnceCell<alloc::collections::BTreeSet<usize>>,
}
impl OverlayIndex {
    fn insert(&mut self, child: usize) {
        self.index.resize((self.count+1)*8,0);
        let n=jobs_k::ffi::la_jobs_overlay_put(&mut self.index,child as u64).unwrap();
        assert_ne!(n,0,"overlay insert refused");
        self.count=n.try_into().unwrap();
        self.view.take();
    }
    pub fn ordered(&self) -> &alloc::collections::BTreeSet<usize> {
        self.view.get_or_init(|| {
            let mut result=vec![0;self.count];
            assert!(jobs_k::ffi::la_jobs_overlay_view(&self.index,&mut result).unwrap(),"ordered overlay required");
            // Collection must not hide a repeated or out-of-order K key.
            assert!(result.windows(2).all(|pair|pair[0]<pair[1]));
            result.into_iter().map(|n|usize::try_from(n).unwrap()).collect()
        })
    }
    fn range(&self, range: core::ops::Range<usize>) -> alloc::collections::btree_set::Range<'_,usize> {
        self.ordered().range(range)
    }
}
impl IntoIterator for OverlayIndex {
    type Item=usize;
    type IntoIter=core::ops::Range<usize>;
    fn into_iter(self) -> Self::IntoIter {
        // Retirement consumes one step per child and discards each value.
        0..self.count
    }
}
impl Bookmark {
    fn row(&self)->[u64;5] {
        [self.fragment.0 as u64,self.serial,self.first as u64,self.end as u64,
            (self.overlays.count!=0) as u64]
    }
    pub(crate) fn view(&self,node:NodeKey,prev:FragmentId)->Option<(usize,usize)> {
        let mut result=[0;3];
        let key=node.index as u64 | ((node.generation as u64)<<32);
        jobs_k::ffi::la_jobs_bookmark(&self.row(),key,prev.0,&mut result).unwrap()
            .then(||(result[0] as usize,result[1] as usize))
    }
}
