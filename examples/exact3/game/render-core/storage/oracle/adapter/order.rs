// The caller supplies the Rust Owner values and storage loans. K selects
// probe addresses, edits and publication order, including seeded faults.
use crate::rc_native as k;
fn owner_parts(owner: &Owner) -> (u32, u32, u32, &[u8]) {
    match owner {
        Owner::Entity(e) => (0, e.index, e.generation, &[]),
        Owner::Instance { scope: (a, b), key } => (1, *a, *b, key.as_ref()),
    }
}
fn compare_entry(a: &Entry, b: &Entry) -> i32 {
    let (ka, aa, ab, ak) = owner_parts(&a.0 .1);
    let (kb, ba, bb, bk) = owner_parts(&b.0 .1);
    k::rc_order_cmp(
        a.0 .0,
        ka,
        aa,
        ab,
        ak,
        u32::from(a.0 .2),
        b.0 .0,
        kb,
        ba,
        bb,
        bk,
        u32::from(b.0 .2),
    )
    .unwrap()
}
impl PartialEq for Entry {
    fn eq(&self, other: &Self) -> bool {
        compare_entry(self, other) == 0
    }
}
impl Eq for Entry {}
impl PartialOrd for Entry {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}
impl Ord for Entry {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        compare_entry(self, other).cmp(&0)
    }
}

#[derive(Default)]
pub(crate) struct Chunks {
    used: Vec<u8>,
    high: u32,
}
impl Chunks {
    fn take(&mut self, order: &mut Mirror) -> u32 {
        self.used.resize(self.high as usize + 1, 0);
        let result = k::rc_chunks_take(&mut self.used, self.high).unwrap();
        assert_ne!(result, u64::MAX);
        self.high = (result >> 32) as u32;
        order.reserve(self.high * CHUNK);
        result as u32
    }
    fn give(&mut self, id: u32) {
        self.high = k::rc_chunks_give(&mut self.used, self.high, id).unwrap();
        assert_ne!(self.high, u32::MAX);
    }
    pub fn high(&self) -> u32 {
        self.high
    }
}

fn publish(chunk: &Chunk, from: usize, order: &mut Mirror) -> u64 {
    let entries = &chunk.entries[from..];
    if entries.is_empty() {
        return 0;
    }
    let mut ids = [0u32; CHUNK as usize];
    for (dst, entry) in ids.iter_mut().zip(entries) {
        *dst = entry.1;
    }
    let first = k::rc_order_position(chunk.id, from as u32).unwrap();
    order.write_run(first, entries.len() as u32, |dst| {
        assert!(k::rc_order_bytes(&ids[..entries.len()], dst).unwrap());
    })
}
impl List {
    #[cfg(all(test, debug_assertions))]
    pub fn planning_work(&self) -> u64 {
        self.planning_steps.get()
    }
    #[cfg(test)]
    fn planning_step(&self) {
        #[cfg(debug_assertions)]
        self.planning_steps.set(self.planning_steps.get() + 1);
    }
    pub fn len(&self) -> u32 {
        self.len
    }
    pub fn iter(&self) -> impl Iterator<Item = u32> + '_ {
        let mut cursor = [0, self.len];
        std::iter::from_fn(move || {
            let width = self
                .chunks
                .get(cursor[0] as usize)
                .map_or(0, |c| c.entries.len() as u32);
            let loan = k::rc_order_walk(&mut cursor, self.chunks.len() as u32, width).unwrap();
            if loan == 0 {
                return None;
            }
            assert_ne!(loan, u64::MAX);
            let dir = (loan >> 32) as usize;
            Some(&self.chunks[dir].entries[..loan as u32 as usize])
        })
        .flatten()
        .map(|e| e.1)
    }
    fn seek(&self, entry: &Entry, bucket: bool, planning: bool) -> (usize, usize, bool) {
        let mut s = [0; 8];
        let mut code = k::rc_order_seek(&mut s, self.chunks.len() as u32, bucket).unwrap();
        while code != 0 {
            let c = &self.chunks[s[1] as usize];
            let cmp = match code {
                1 => compare_entry(&c.entries[0], entry),
                2 => 0,
                3 => compare_entry(&c.entries[s[2] as usize], entry),
                _ => unreachable!("order probe"),
            };
            code = k::rc_order_probe(&mut s, cmp, c.entries.len() as u32).unwrap();
            if !planning && code == 2 {
                #[cfg(debug_assertions)]
                self.planning_steps
                    .set(self.planning_steps.get() + u64::from(s[5]));
            }
        }
        if planning || bucket {
            #[cfg(debug_assertions)]
            self.planning_steps
                .set(self.planning_steps.get() + u64::from(s[5]));
        }
        (s[1] as usize, s[2] as usize, s[6] != 0)
    }
    pub fn bucket(&self, entry: &Entry) -> (u32, &[Entry]) {
        let c = &self.chunks[self.seek(entry, true, true).0];
        (c.id, &c.entries)
    }
    pub fn position(&self, entry: &Entry) -> u32 {
        let (index, place, found) = self.seek(entry, false, true);
        assert!(found, "an ordered record");
        k::rc_order_position(self.chunks[index].id, place as u32).unwrap()
    }

    pub fn insert(
        &mut self,
        entry: Entry,
        chunks: &mut Chunks,
        edits: &mut impl Observer,
        order: &mut Mirror,
        to_end: bool,
    ) -> u64 {
        let (at, place, found) = self.seek(&entry, false, false);
        let size = self.chunks.get(at).map_or(0, |c| c.entries.len() as u32);
        let mut p = [0; 30];
        let result = k::rc_list_insert(
            &mut p,
            self.chunks.len() as u32,
            self.len,
            at as u32,
            size,
            place as u32,
            found,
            to_end,
        )
        .unwrap();
        assert_eq!(result, 0, "a row ordered twice");
        self.apply(&p, entry, chunks, edits, order, to_end)
    }
    pub fn remove(
        &mut self,
        entry: Entry,
        chunks: &mut Chunks,
        edits: &mut impl Observer,
        order: &mut Mirror,
        to_end: bool,
    ) -> u64 {
        let (at, place, found) = self.seek(&entry, false, false);
        let size = self.chunks.get(at).map_or(0, |c| c.entries.len() as u32);
        let following = self
            .chunks
            .get(at + 1)
            .map_or(0, |c| c.entries.len() as u32);
        let mut p = [0; 30];
        let result = k::rc_list_remove(
            &mut p,
            self.chunks.len() as u32,
            self.len,
            at as u32,
            size,
            place as u32,
            following,
            found,
            to_end,
        )
        .unwrap();
        assert_eq!(result, 0, "an ordered row");
        self.apply(&p, entry, chunks, edits, order, to_end)
    }
    pub fn rekey(
        &mut self,
        mut entry: Entry,
        sort: u64,
        chunks: &mut Chunks,
        edits: &mut impl Observer,
        order: &mut Mirror,
        to_end: bool,
    ) -> u64 {
        let (at, place, found) = self.seek(&entry, false, false);
        entry.0 .0 = sort;
        let current = &self.chunks[at].entries;
        let following = self
            .chunks
            .get(at + 1)
            .map_or(0, |c| c.entries.len() as u32);
        let previous = at
            .checked_sub(1)
            .map_or(0, |i| self.chunks[i].entries.len() as u32);
        let mut sides = [0; 2];
        assert!(k::rc_order_sides(
            &mut sides,
            at as u32,
            current.len() as u32,
            place as u32,
            previous,
            following
        )
        .unwrap());
        let adjacent = |addr: u32| {
            (addr != u32::MAX)
                .then(|| &self.chunks[(addr >> 9) as usize].entries[(addr & 511) as usize])
        };
        let prev = adjacent(sides[0]);
        let next = adjacent(sides[1]);
        let mut p = [0; 30];
        let result = k::rc_list_rekey(
            &mut p,
            self.chunks.len() as u32,
            self.len,
            at as u32,
            current.len() as u32,
            place as u32,
            following,
            prev.map_or(-1, |e| compare_entry(e, &entry)),
            next.map_or(1, |e| compare_entry(e, &entry)),
            found,
            to_end,
        )
        .unwrap();
        assert_eq!(result, 0, "an ordered row");
        self.apply(&p, entry, chunks, edits, order, to_end)
    }
    fn apply(
        &mut self,
        p: &[u32; 30],
        entry: Entry,
        chunks: &mut Chunks,
        edits: &mut impl Observer,
        order: &mut Mirror,
        to_end: bool,
    ) -> u64 {
        self.len = p[1];
        #[cfg(all(test, debug_assertions))]
        {
            self.directory_moves += u64::from(p[2]);
        }
        let mut marked = 0;
        let mut value = Some(entry);
        for op in p[3..].chunks_exact(3).take(p[0] as usize) {
            let at = op[1] as usize;
            let slot = op[2] as usize;
            match op[0] {
                1 => self.chunks.insert(
                    at,
                    Chunk {
                        id: chunks.take(order),
                        entries: Vec::new(),
                    },
                ),
                2 => {
                    let entries = self.chunks[at].entries.split_off(slot);
                    self.chunks.insert(
                        at + 1,
                        Chunk {
                            id: chunks.take(order),
                            entries,
                        },
                    );
                }
                3 => self.chunks[at].entries.insert(slot, value.take().unwrap()),
                4 => edits.touch(self.chunks[at].id, &self.chunks[at].entries),
                5 => marked += publish(&self.chunks[at], slot, order),
                6 => {
                    for chunk in &self.chunks[at..] {
                        marked += publish(chunk, 0, order);
                    }
                }
                7 => {
                    self.chunks[at].entries.remove(slot);
                }
                8 => {
                    let old = self.chunks.remove(at);
                    edits.touch(old.id, &[]);
                    chunks.give(old.id);
                }
                9 => {
                    let old = self.chunks.remove(at + 1);
                    self.chunks[at].entries.extend(old.entries);
                    edits.touch(old.id, &[]);
                    chunks.give(old.id);
                }
                10 => self.chunks[at].entries[slot].0 .0 = value.as_ref().unwrap().0 .0,
                11 => marked += self.insert(value.take().unwrap(), chunks, edits, order, to_end),
                _ => unreachable!("unknown K order operation"),
            }
        }
        marked
    }
}
