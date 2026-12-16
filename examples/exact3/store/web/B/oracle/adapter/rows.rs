use crate::k;
use std::ops::Bound;

pub(crate) const BUFFER: usize = 256 * 1024;
pub(crate) const CHECKSUMMED: usize = 0;
pub(crate) const COPIED: usize = 1;
const COMPARES: usize = 2;
const MOVES: usize = 3;
pub(crate) const CARRIED: usize = 4;
pub(crate) type Edit<'a> = (&'a [u8], Option<&'a [u8]>);
type Place = (u32, u32);

#[derive(Default)]
pub(crate) struct Rows {
    pub(crate) buffers: Vec<Vec<u8>>,
    room_state: [u64; 3],
    handles: Vec<[u32; 4]>,
    leaves: Vec<[u32; 2]>,
    gathered: Vec<[u32; 6]>,
    pub(crate) put_bytes: u64,
    pub(crate) entries: u64,
    pub(crate) longest: usize,
    key_lengths: Vec<u32>,
    #[cfg(test)]
    pub(crate) work: [std::cell::Cell<u64>; 5],
    #[cfg(test)]
    pub(crate) seeded: u8,
}

impl Rows {
    pub(crate) fn count(&self, _kind: usize, _n: usize) {
        #[cfg(test)]
        self.work[_kind].set(k::sw_rows_count(self.work[_kind].get(), _n as u64).unwrap());
    }
    fn seed(&self) -> u8 {
        #[cfg(test)]
        return self.seeded;
        #[cfg(not(test))]
        return 0;
    }
    pub(crate) fn max_key(&self) -> usize {
        k::sw_rows_max_key(self.key_lengths.len() as u32).unwrap() as usize
    }
    fn edit(&self, h: &[u32]) -> Edit<'_> {
        let mut span = [0; 4];
        let put = k::sw_rows_view(h, &mut span).unwrap();
        let [buffer, start, middle, end] = span.map(|n| n as usize);
        let b = &self.buffers[buffer];
        (&b[start..middle], put.then(|| &b[middle..end]))
    }
    fn seek(&self, key: &[u8], after: bool) -> Place {
        let mut c = [0; 6];
        let mut found = &[][..];
        loop {
            let handle =
                k::sw_rows_seek(&mut c, self.leaves.as_flattened(), key, found, after).unwrap();
            if handle == u32::MAX {
                break;
            }
            found = self.edit(&self.handles[handle as usize]).0;
        }
        self.count(COMPARES, c[5] as usize);
        (c[3], c[4])
    }
    fn at(&self, place: Place) -> Option<Edit<'_>> {
        let i = k::sw_rows_at(self.leaves.as_flattened(), place.0, place.1).unwrap();
        self.handles.get(i as usize).map(|h| self.edit(h))
    }
    pub(crate) fn get(&self, key: &[u8]) -> Option<Option<&[u8]>> {
        let (found, value) = self.at(self.seek(key, false))?;
        k::sw_rows_get(key, found).unwrap().then_some(value)
    }
    pub(crate) fn room(&mut self, size: usize) -> usize {
        let open = self.room_state[1] as usize;
        let available = self.buffers.get(open).map_or(0, |b| b.capacity() - b.len());
        let index = k::sw_rows_room(
            &mut self.room_state,
            size as u32,
            self.buffers.len() as u32,
            available as u32,
        )
        .unwrap();
        if index as usize == self.buffers.len() {
            self.buffers
                .push(Vec::with_capacity(self.room_state[2] as usize));
        }
        index as usize
    }
    fn handle(&mut self, index: usize, key: usize, value: Option<usize>) -> [u32; 6] {
        let mut row = [0; 6];
        let mut stats = [self.entries, self.longest as u64];
        assert!(k::sw_rows_handle(
            &mut stats,
            index as u32,
            self.buffers[index].len() as u32,
            key as u32,
            value.map_or(u32::MAX, |n| n as u32),
            &mut row
        )
        .unwrap());
        self.entries = stats[0];
        self.longest = stats[1] as usize;
        row
    }
    pub(crate) fn apply(&mut self, key: &[u8], value: Option<&[u8]>) {
        let size = k::sw_rows_size(key.len() as u32, value.map_or(u32::MAX, |v| v.len() as u32))
            .unwrap() as usize;
        let index = self.room(size);
        let b = &mut self.buffers[index];
        let pos = b.len();
        b.resize(pos + size, 0);
        assert!(k::sw_rows_apply(key, value.unwrap_or_default(), &mut b[pos..]).unwrap());
        let h = self.handle(index, key.len(), value.map(|v| v.len()));
        self.link(h);
    }
    pub(crate) fn gather(&mut self, index: usize, key: usize, value: Option<usize>) {
        let mut h = self.handle(index, key, value);
        if self.seed() == 3 {
            return self.link(h);
        }
        let stored = self.edit(&h).0;
        assert!(k::sw_rows_gather(stored, &mut h).unwrap());
        self.count(MOVES, 1);
        self.gathered.push([0; 6]);
        assert!(k::sw_rows_stage(&h, self.gathered.last_mut().unwrap()).unwrap());
    }
    fn link(&mut self, h: [u32; 6]) {
        let k = self.edit(&h).0;
        let place = self.seek(k, false);
        let prior = self.at(place);
        self.count(COMPARES, prior.is_some() as usize);
        let same = prior.is_some_and(|(key, _)| k::sw_rows_get(k, key).unwrap());
        let mut p = [0; 6];
        let n = k::sw_rows_plan(&mut p, self.leaves.as_flattened(), place.0, place.1, same).unwrap()
            as usize;
        self.leaves.resize(n, [0; 2]);
        self.handles.resize(n * 256, [0; 4]);
        let lose = self.seed() == 1;
        assert!(k::sw_rows_link(
            &mut p,
            self.leaves.as_flattened_mut(),
            self.handles.as_flattened_mut(),
            &h,
            same,
            lose
        )
        .unwrap());
        self.count(MOVES, p[5] as usize);
        self.put_bytes = k::sw_rows_put_bytes(self.put_bytes, h[2], p[4], h[3]).unwrap();
        let update = |lengths: &mut Vec<u32>| k::sw_rows_puts(lengths, h[2], p[4], h[3]).unwrap();
        let mut n = update(&mut self.key_lengths);
        if n == u32::MAX {
            self.key_lengths.resize(h[2] as usize + 1, 0);
            n = update(&mut self.key_lengths);
        }
        self.key_lengths.truncate(n as usize);
    }
    pub(crate) fn merged(&mut self) -> Vec<[u32; 6]> {
        let mut src = std::mem::take(&mut self.gathered);
        #[cfg(test)]
        let _copy = (self.seed() == 4).then(|| (self.count(MOVES, src.len()), src.clone()));
        let mut runs = Vec::new();
        let mut dst: Vec<[u32; 6]> = Vec::new();
        let mut s = [0; 16];
        let mut keys = (&[][..], &[][..]);
        loop {
            let op = k::sw_rows_merge(
                &mut s,
                src.as_flattened(),
                dst.as_flattened_mut(),
                &mut runs,
                keys.0,
                keys.1,
                self.seed() == 2,
            )
            .unwrap();
            match op {
                0 => break,
                1 => runs.resize(s[2] as usize, 0),
                2 => {
                    runs.resize(s[2] as usize, 0);
                    dst.resize(src.len(), [0; 6]);
                }
                3 => std::mem::swap(&mut src, &mut dst),
                4 => {
                    keys = (
                        self.edit(&src[s[8] as usize]).0,
                        self.edit(&src[s[9] as usize]).0,
                    )
                }
                _ => unreachable!(),
            }
        }
        self.count(COMPARES, s[10] as usize);
        self.count(MOVES, s[11] as usize);
        src.truncate(s[15] as usize);
        src
    }
    pub(crate) fn order(&mut self) {
        if self.seed() == 3 {
            return;
        }
        let src = self.merged();
        let count = k::sw_rows_leaf_count(src.len() as u32).unwrap() as usize;
        self.leaves.reserve_exact(count);
        self.handles.reserve_exact(256 * count);
        self.leaves.resize(count, [0; 2]);
        self.handles.resize(count * 256, [0; 4]);
        let mut stats = [0; 3];
        assert!(k::sw_rows_order(
            src.as_flattened(),
            self.handles.as_flattened_mut(),
            self.leaves.as_flattened_mut(),
            &mut stats
        )
        .unwrap());
        self.put_bytes = stats[0];
        self.count(MOVES, stats[2] as usize);
        self.key_lengths.resize(stats[1] as usize, 0);
        let n = k::sw_rows_histogram(src.as_flattened(), &mut self.key_lengths).unwrap();
        self.key_lengths.truncate(n as usize);
        #[cfg(test)]
        if self.seed() == 5 {
            (0..self.longest).for_each(|_| drop(std::hint::black_box(vec![0u8; 8])));
        }
    }
    pub(crate) fn range(&self, lo: Bound<&[u8]>, hi: Bound<&[u8]>) -> Edits<'_> {
        let bound = |endpoint, upper| {
            let (tag, key) = match endpoint {
                Bound::Included(k) => (1, k),
                Bound::Excluded(k) => (2, k),
                Bound::Unbounded => (0, &[][..]),
            };
            match k::sw_rows_bound(tag, upper).unwrap() {
                0 => (0, 0),
                1 => (self.leaves.len() as u32, 0),
                op => self.seek(key, op == 3),
            }
        };
        let low = bound(lo, false);
        let high = bound(hi, true);
        Edits {
            rows: self,
            ends: [low.0, low.1, high.0, high.1],
        }
    }
}
pub(crate) struct Edits<'a> {
    rows: &'a Rows,
    ends: [u32; 4],
}
impl<'a> Edits<'a> {
    fn step(&mut self, reverse: bool) -> Option<Edit<'a>> {
        let i = k::sw_rows_next(&mut self.ends, self.rows.leaves.as_flattened(), reverse).unwrap();
        self.rows.handles.get(i as usize).map(|h| self.rows.edit(h))
    }
}
impl<'a> Iterator for Edits<'a> {
    type Item = Edit<'a>;
    fn next(&mut self) -> Option<Self::Item> {
        self.step(false)
    }
}
impl DoubleEndedIterator for Edits<'_> {
    fn next_back(&mut self) -> Option<Self::Item> {
        self.step(true)
    }
}
