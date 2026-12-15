#[derive(Default)]
struct Source {
    directory: Vec<u64>,
    bytes: Vec<u8>,
}
impl Source {
    fn get(&self, digest: &u64) -> Option<&[u8]> {
        let i = k::gc_content_find(&self.directory, *digest).unwrap();
        if i == u32::MAX {
            return None;
        }
        Some(self.entry(i).1)
    }
    fn entry(&self, i: u32) -> (u64, &[u8]) {
        let v = k::gc_content_each(&self.directory, i).unwrap();
        let start = v.first as usize;
        (v.digest, &self.bytes[start..start + v.count as usize])
    }
}
impl Content {
    pub fn each(&self, mut f: impl FnMut(u64, &[u8])) {
        let s = self.0.borrow();
        for i in 0..s.directory.len() / 6 {
            let (id, bytes) = s.entry(u32::try_from(i).unwrap());
            f(id, bytes);
        }
    }
    fn insert(&self, digest: u64, bytes: Rc<[u8]>) {
        let mut source = self.0.borrow_mut();
        let Source {
            directory,
            bytes: store,
        } = &mut *source;
        let used = store.len();
        let count = directory.len() / 6;
        directory.resize(directory.len() + 6, 0);
        store.resize(used + bytes.len(), 0);
        let r = k::gc_content_add_seeded(
            directory,
            store,
            count.try_into().unwrap(),
            used.try_into().unwrap(),
            digest,
            &bytes,
        )
        .unwrap();
        directory.truncate(r.count as usize * 6);
        store.truncate(r.used as usize);
        if r.code != 0 {
            raise(collision(digest));
        }
    }
}
