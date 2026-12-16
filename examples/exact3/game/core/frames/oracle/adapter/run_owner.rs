#[allow(unsafe_code, unused_imports, dead_code)]
mod native {
    #[link(name="runs",kind="static")]
    extern "C" {}
    include!(env!("RUN_ABI"));
}

// A proof copy has its own typed rows. Rehydrate the retained prefix in
// a private owner on first use, without sharing the live session.
struct Directory(native::host::Session);
impl Directory {
    fn new() -> Self {
        let mut s = native::host::Session::new(1).unwrap();
        s.create(0).unwrap();
        assert!(s.prepare(0, false, &mut [0;3]).unwrap());
        Self(s)
    }
    fn put(&mut self, owner: &Owner, look: u64) -> [u64; 7] {
        let (instance, a, b, bytes): (_, _, _, &[u8]) = match owner {
            Owner::Entity(e) => (false, e.index, e.generation, &[]),
            Owner::Instance {scope, key} => (true, scope.0, scope.1, key),
        };
        let mut result = [0; 7];
        assert!(self.0.declare(0, instance, a, b, bytes, look, &mut result).unwrap());
        result
    }
}
impl Drop for Directory {
    fn drop(&mut self) {
        let released = self.0.retire(0);
        if !std::thread::panicking() { assert_eq!(released.unwrap(), true); }
    }
}

// The private tests inspect whether the auxiliary tree was built.
// Native storage here counts initialized links, excluding arena slack.
// The injected early-index fault still allocates the real Rust map.
pub(super) enum Links {
    Native(usize),
    #[cfg(all(test, debug_assertions))]
    Forced(crate::data::OrderedMap<RowKey, usize>),
}
#[cfg(all(test, debug_assertions))]
impl Links {
    pub(super) fn retained_storage(&self) -> (usize,usize) {
        match self {
            Self::Native(n) => (n * std::mem::size_of::<[u32;3]>(), 1),
            Self::Forced(map) => map.retained_storage(),
        }
    }
}
#[derive(Default)]
pub(super) struct Declarations(pub(super) Option<Box<Links>>, Option<Box<Directory>>);
impl Clone for Declarations {
    fn clone(&self) -> Self { Self::default() }
}
impl Run {
    fn directory(&mut self) -> &mut Directory {
        if self.index.1.is_none() {
            let mut directory = Directory::new();
            for ((owner,look),_,_) in &self.rows[..self.used] {
                directory.put(owner,*look);
            }
            self.index.1 = Some(Box::new(directory));
        }
        self.index.1.as_deref_mut().unwrap()
    }
    pub(super) fn prepare_directory(&mut self) {
        let published = self.published;
        let mut prefix = [0;3];
        assert!(self.directory().0.prepare(0, published, &mut prefix).unwrap());
        self.index.0 = None;
        (self.same, self.declared, self.published) = (prefix[2]!=0, prefix[1] as usize, false);
        self.used = prefix[0] as usize;
    }
    pub(super) fn declare_instance(&mut self, scope: (u32,u32), look: u64, empty: fn() -> Erased) -> usize {
        let owner = Owner::Instance { scope, key: self.writer.as_bytes().into() };
        self.declare((owner, look), empty)
    }
    pub(super) fn declare(&mut self, key: RowKey, empty: fn() -> Erased) -> usize {
        let [slot, used, same, reuse, steps, builds, links] = self.directory().put(&key.0, key.1);
        let at = slot as usize;
        #[cfg(debug_assertions)]
        {
            self.declaration_steps += steps;
            self.index_builds += builds as usize;
        }
        #[cfg(not(debug_assertions))]
        let _ = (steps, builds);
        if links != 0 {
            **self.index.0.get_or_insert_with(|| Box::new(Links::Native(0))) = Links::Native(links as usize);
        }
        #[cfg(all(test, debug_assertions))]
        if self.declaration_seed == 2 && self.used > 0 && links == 0 {
            let index = self.index.0.get_or_insert_with(|| {
                self.index_builds += 1;
                let mut map = crate::data::OrderedMap::default();
                for (i,row) in self.rows[..self.used].iter().enumerate() {
                    map.insert(row.0.clone(),i);
                }
                Box::new(Links::Forced(map))
            });
            if let Links::Forced(map) = &mut **index { map.insert(key.clone(), at); }
        }
        self.used = used as usize;
        self.same = same != 0;
        if at == self.rows.len() {
            self.rows.push((key, empty(), Default::default()));
        } else if reuse == 0 {
            self.rows[at].0 = key;
            self.rows[at].2.born = 0;
        }
        at
    }
}
