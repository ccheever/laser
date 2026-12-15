#[allow(unsafe_code, dead_code, unused_imports)]
mod directory {
    include!(concat!(env!("GM_WORK"), "/abi/gm_directory.rs"));
}

// Only the retained values have a Rust representation. The two column
// loans are opaque outside the K directory and its memory visitor.
pub(super) struct Slots<T> {
    head: directory::GmDirectory,
    keys: Vec<u64>,
    pub(super) marks: Vec<u32>,
    pub(super) handles: Vec<Option<T>>,
}

impl<T> Default for Slots<T> {
    fn default() -> Self {
        Self {
            head: Default::default(),
            keys: Vec::new(),
            marks: Vec::new(),
            handles: Vec::new(),
        }
    }
}
impl<T> Slots<T> {
    fn position(&self, key: u64) -> usize {
        directory::gm_directory_find(&self.keys, &self.marks, key).unwrap() as usize
    }
    fn edit(&mut self, key: u64, erase: bool) -> usize {
        directory::gm_directory_edit(&mut self.head, &mut self.keys, &mut self.marks, key, erase)
            .unwrap() as usize
    }
    pub(super) fn is_empty(&self) -> bool {
        directory::gm_directory_empty(self.head).unwrap()
    }
    pub(super) fn clear(&mut self) {
        directory::gm_directory_clear(&mut self.head).unwrap();
        self.keys.clear();
        self.marks.clear();
        self.handles.clear();
    }
    fn take_all(mut self, mut deliver: impl FnMut(u64, T)) {
        let mut at = 0;
        loop {
            let slot = directory::gm_directory_next(&self.marks, at).unwrap();
            let Some(&key) = self.keys.get(slot as usize) else { return };
            deliver(key, self.handles[slot as usize].take().unwrap());
            at = slot + 1;
        }
    }
    fn put(&mut self, key: u64, object: T) -> Option<T> {
        let requested = directory::gm_directory_capacity(self.head, self.marks.len() as u32).unwrap();
        if requested != 0 {
            let old = std::mem::take(self);
            self.keys.resize(requested as usize, 0);
            self.marks.resize(requested as usize, 0);
            self.handles.resize_with(requested as usize, || None);
            old.take_all(|key, object| {
                let at = self.edit(key, false);
                self.handles[at] = Some(object);
            });
        }
        let at = self.edit(key, false);
        self.handles[at].replace(object)
    }
}

pub(super) type Map = Slots<Object>;
fn pair((kind, id): (u32, u32)) -> u64 {
    (u64::from(kind) << 32) | u64::from(id)
}
impl Map {
    pub(super) fn get(&self, key: &(u32, u32)) -> Option<&Object> {
        self.handles.get(self.position(pair(*key)))?.as_ref()
    }
    #[cfg(test)]
    pub(super) fn contains_key(&self, key: &(u32, u32)) -> bool {
        self.get(key).is_some()
    }
    pub(super) fn insert(&mut self, key: (u32, u32), object: Object) -> Option<Object> {
        self.put(pair(key), object)
    }
    pub(super) fn remove(&mut self, key: &(u32, u32)) -> Option<Object> {
        let at = self.edit(pair(*key), true);
        self.handles.get_mut(at)?.take()
    }
    pub(super) fn extend(&mut self, staged: Map) {
        staged.take_all(|key, object| { self.put(key, object); });
    }
}
impl std::ops::Index<&(u32, u32)> for Map {
    type Output = Object;
    fn index(&self, key: &(u32, u32)) -> &Object {
        self.get(key).expect("validated resource")
    }
}
