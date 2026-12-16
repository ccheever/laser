#[allow(unsafe_code, unused_imports, dead_code)]
mod pages {
    #[link(name="pages",kind="static")]
    extern "C" {}
    include!(env!("PAGES_ABI"));
}

// A reference to a Scope has to remain stable across insertions.
// Only K translates entity ids to page slots. The boxes carry the
// native RowKey and Dependency payloads borrowed at those slots.
#[derive(Default)]
pub(super) struct ScopeTable {
    directory: std::cell::RefCell<Option<pages::host::Session>>,
    slots: Vec<Option<Box<[Option<Scope>]>>>,
    pub(super) pages: Vec<u32>,
    inactive: Vec<u32>,
}
impl Clone for ScopeTable {
    fn clone(&self) -> Self {
        let mut copy = Self::default();
        for page in &self.pages {
            for j in 0..512 {
                let key = page * 512 + j;
                if let Some(row) = self.get(key) {
                    *copy.entry(key) = Some(row.clone());
                    copy.sync(key);
                }
            }
        }
        copy
    }
}
impl ScopeTable {
    fn locate(&self, key: u32) -> Option<usize> {
        let slot = self.directory.borrow_mut().as_mut()?.locate(0,key).unwrap();
        (slot != u32::MAX).then_some(slot as usize)
    }
    pub(super) fn get(&self, key: u32) -> Option<&Scope> {
        let slot = self.locate(key)?;
        self.slots[slot/512].as_ref().unwrap()[slot%512].as_ref()
    }
    fn change(&mut self, key: u32, remove: bool, data: &[u64]) -> usize {
        let directory = self.directory.get_mut().get_or_insert_with(|| {
            let mut s = pages::host::Session::new(1).unwrap();
            s.create(0).unwrap();
            s
        });
        let mut sizes = [0;2];
        let slot = directory.change(0,key,remove,data,&mut sizes).unwrap();
        assert_ne!(slot,u32::MAX);
        if self.pages.len()!=sizes[0] as usize {
            self.pages.resize(sizes[0] as usize,0);
            assert!(directory.pages(0,&mut self.pages).unwrap());
        }
        self.inactive.resize(sizes[1] as usize,0);
        slot as usize
    }
    pub(super) fn entry(&mut self, key: u32) -> &mut Option<Scope> {
        let slot = self.locate(key).unwrap_or_else(|| self.change(key,false,&[]));
        if slot/512 >= self.slots.len() { self.slots.resize_with(slot/512+1,Default::default); }
        let page = self.slots[slot/512].get_or_insert_with(|| vec![None;512].into_boxed_slice());
        &mut page[slot%512]
    }
    pub(super) fn sync(&mut self, key: u32) {
        let row = self.get(key).unwrap();
        let data = [row.stage as u64,row.epoch,row.reads.first,row.rows.len() as u64,
            row.rows.capacity() as u64,row.reads.own.len() as u64,row.reads.own.capacity() as u64,
            row.reads.other.len() as u64,row.reads.other.capacity() as u64];
        assert!(data[3..].iter().all(|v| u32::try_from(*v).is_ok()));
        self.change(key,false,&data);
    }
    pub(super) fn resize(&mut self, key: u32, added: bool, removed: bool) {
        assert_ne!(added,removed);
        if removed { self.change(key,true,&[]); } else { self.sync(key); }
    }
    pub(super) fn reserve_removals(&mut self, n: usize) {
        if n!=0 {
            self.inactive.reserve(n);
            assert!(self.directory.get_mut().as_mut().unwrap().reserve(0,n.try_into().unwrap()).unwrap());
        }
    }
    pub(super) fn compact(&mut self, limit: usize) -> usize {
        let Some(s) = self.directory.get_mut() else { return limit };
        let budget = limit.min(u32::MAX as usize);
        let left = s.compact(0,budget as u32,&mut self.inactive).unwrap();
        for &slot in self.inactive.iter().skip(budget) {
            drop(self.slots[slot as usize].take().unwrap());
        }
        self.inactive.truncate(budget);
        limit-budget+left as usize
    }
    #[cfg(all(debug_assertions,test))]
    pub(super) fn retained_bytes(&self) -> usize {
        self.directory.borrow_mut().as_mut().map_or(0, |s| {
            s.retained(0,std::mem::size_of::<Option<Scope>>() as u64).unwrap() as usize
        })
    }
}
