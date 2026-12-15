// The generated binding lends three word buffers to K. Only the typed
// Rust values stay here. K assigns a token for each V and recycles it.
pub struct Pages<V> {
    meta: Vec<u64>,
    pool: Vec<u64>,
    spare: Vec<u32>,
    values: Vec<Option<V>>,
    #[cfg(test)]
    index: Directory,
}

impl<V> Default for Pages<V> {
    fn default() -> Self {
        Self {
            meta: Vec::new(),
            pool: Vec::new(),
            spare: Vec::new(),
            values: Vec::new(),
            #[cfg(test)]
            index: Directory::default(),
        }
    }
}

fn token(reply: u64) -> Option<usize> {
    assert!(reply >> 32 <= 1);
    (reply != 0).then_some(reply as u32 as usize)
}

impl<V> Pages<V> {
    fn read(&self, op: u32, slot: u128) -> u64 {
        layout_k::la_table_read(&self.meta, &self.pool, op, slot as u64, (slot >> 64) as u64)
            .unwrap()
    }
    fn change(&mut self, op: u32, slot: u128) -> Option<usize> {
        loop {
            let mut answer = [0; 2];
            let code = layout_k::la_table_change(
                &mut self.meta,
                &mut self.pool,
                &mut self.spare,
                op,
                slot as u64,
                (slot >> 64) as u64,
                &mut answer,
            )
            .unwrap();
            let size = answer[0] as usize;
            match code {
                0 => {
                    if answer[1] != 0 {
                        self.meta.truncate(answer[1] as usize);
                        self.meta.shrink_to_fit();
                    }
                    #[cfg(test)]
                    self.index.project(&self.meta);
                    return token(answer[0]);
                }
                1 => self.meta.resize(size, 0),
                2 => self.pool.resize(size, 0),
                3 => {
                    self.spare.resize(size, 0);
                    self.values.resize_with(size, || None);
                }
                _ => panic!("K page storage limit"),
            }
        }
    }
    pub fn get(&self, key: &impl PageKey) -> Option<&V> {
        self.values[token(self.read(24, key.slot()))?].as_ref()
    }
    pub fn get_mut(&mut self, key: &impl PageKey) -> Option<&mut V> {
        let i = token(self.read(25, key.slot()))?;
        self.values[i].as_mut()
    }
    pub fn find(&self, key: &impl PageKey) -> Option<&V> {
        self.values[token(self.read(31, key.slot()))?].as_ref()
    }
    pub fn find_mut(&mut self, key: &impl PageKey) -> Option<&mut V> {
        let i = token(self.read(32, key.slot()))?;
        self.values[i].as_mut()
    }
    pub fn contains_key(&self, key: &impl PageKey) -> bool {
        self.read(33, key.slot()) != 0
    }
    pub fn insert(&mut self, key: impl PageKey, value: V) -> Option<V> {
        let i = self.change(20, key.slot()).unwrap();
        self.values[i].replace(value)
    }
    pub(crate) fn insert_fresh(&mut self, key: impl PageKey, value: V) {
        self.insert_fresh_with(key, move || value);
    }
    pub(crate) fn insert_fresh_with(&mut self, key: impl PageKey, make: impl FnOnce() -> V) {
        let i = self.change(22, key.slot()).unwrap();
        self.values[i] = Some(make());
    }
    pub fn get_or_insert_with(&mut self, key: impl PageKey, make: impl FnOnce() -> V) -> &mut V {
        let slot = key.slot();
        let reply = self.read(21, slot);
        if reply >> 32 == 5 {
            let value = make();
            let i = self.change(20, slot).unwrap();
            self.values[i].insert(value)
        } else {
            self.values[token(reply).unwrap()].as_mut().unwrap()
        }
    }
    fn take(&mut self, op: u32, slot: u128) -> Option<V> {
        let i = self.change(op, slot)?;
        let value = self.values[i].take();
        let reply = layout_k::la_table_drain(&mut self.meta, &mut self.pool).unwrap();
        if let Some(size) = token(reply) {
            self.pool.truncate(size);
            self.pool.shrink_to_fit();
            self.spare = Vec::new();
            self.values = Vec::new();
        }
        value
    }
    pub fn remove(&mut self, key: &impl PageKey) -> Option<V> {
        self.take(23, key.slot())
    }
    pub fn pop(&mut self) -> Option<V> {
        self.take(26, 0)
    }
    pub fn iter(&self) -> impl Iterator<Item = (u128, &V)> {
        let mut cursor = [0; 3];
        core::iter::from_fn(move || {
            let i = token(layout_k::la_table_next(&self.meta, &self.pool, &mut cursor).unwrap())?;
            Some((
                u128::from(cursor[1]) | (u128::from(cursor[2]) << 64),
                self.values[i].as_ref().unwrap(),
            ))
        })
    }
    pub(crate) fn nodes(&self) -> impl Iterator<Item = (NodeKey, &V)> {
        let mut cursor = [0; 3];
        core::iter::from_fn(move || {
            let i = token(layout_k::la_pages_nodes(&self.meta, &self.pool, &mut cursor).unwrap())?;
            Some((
                NodeKey {
                    index: cursor[1] as u32,
                    generation: cursor[2] as u32,
                },
                self.values[i].as_ref().unwrap(),
            ))
        })
    }
    pub fn len(&self) -> usize {
        self.read(27, 0) as usize
    }
    pub fn is_empty(&self) -> bool {
        self.read(28, 0) != 0
    }
    #[cfg(test)]
    pub(crate) fn directory_chunks(&self) -> usize {
        self.index.dense.len() + self.index.sparse.as_deref().map_or(0, |s| s.chunks.len())
    }
}

struct Releasing<V>(Pages<V>, u32);

impl<V> Iterator for Releasing<V> {
    type Item = ();
    fn next(&mut self) -> Option<()> {
        let reply = layout_k::la_pages_release(&mut self.0.meta, &self.0.pool, self.1).unwrap();
        match reply {
            0 => return None,
            1 => (),
            _ => drop(self.0.values[token(reply).unwrap()].take().unwrap()),
        }
        Some(())
    }
    fn size_hint(&self) -> (usize, Option<usize>) {
        if self.1 == 2 {
            return (0, None);
        }
        let mut info = [0; 4];
        assert_eq!(
            layout_k::la_pages_retire(&self.0.meta, 0, &mut info).unwrap(),
            0
        );
        let n = info[3] as usize;
        (n, Some(n))
    }
}

impl<V: 'static> Pages<V> {
    pub fn retire(self, arena: &crate::FragmentArena) {
        let mut info = [0; 4];
        assert_eq!(
            layout_k::la_pages_retire(&self.meta, core::mem::needs_drop::<V>() as u32, &mut info)
                .unwrap(),
            0
        );
        arena.retire_values(0..info[0] as usize);
        arena.retire_values(0..info[1] as usize);
        match info[2] {
            0 => (),
            1 => arena.retire_values(Releasing(self, 1)),
            2 => arena.retire_steps(Releasing(self, 2)),
            _ => unreachable!(),
        }
    }
}

// Read-only views of K's ring and live radix entry / allocation counts.
// Keep the original module tests (including their private field reads).
#[cfg(test)]
const PAGES_PER_CHUNK: usize = 256;
#[cfg(test)]
const DENSE_CHUNKS: usize = 64;
#[cfg(test)]
#[derive(Default)]
struct Directory {
    dense_base: usize,
    dense_len: usize,
    dense: Vec<Chunk>,
    sparse: Option<Box<Sparse>>,
}
#[cfg(test)]
struct Chunk {
    slots: &'static [u8],
}
#[cfg(test)]
struct Sparse {
    entries: usize,
    chunks: Extent,
}
#[cfg(test)]
struct Extent(usize, usize);
#[cfg(test)]
impl Extent {
    fn len(&self) -> usize {
        self.0
    }
    fn capacity(&self) -> usize {
        self.1
    }
}
#[cfg(test)]
impl Directory {
    fn project(&mut self, meta: &[u64]) {
        let mut info = [0; 7];
        assert_eq!(layout_k::la_pages_directory(meta, &mut info).unwrap(), 0);
        self.dense_base = info[0] as usize;
        self.dense_len = info[1] as usize;
        self.dense.clear();
        self.dense.extend((0..info[2]).map(|bit| Chunk {
            slots: if (info[3] >> bit) & 1 != 0 { &[1] } else { &[] },
        }));
        self.sparse = (info[4] != 0).then(|| {
            Box::new(Sparse {
                entries: info[4] as usize,
                chunks: Extent(info[5] as usize, info[6] as usize),
            })
        });
    }
}
