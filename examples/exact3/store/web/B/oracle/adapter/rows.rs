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

// Strides count words in a flattened K loan. Check before growing it.
fn width(length: usize, stride: u32, put: bool) -> u32 {
    let mut result = [0];
    assert!(
        k::sw_rows_narrow(u64::try_from(length).unwrap(), stride, put, &mut result).unwrap(),
        "row loan exceeds K width"
    );
    result[0]
}

fn word(n: usize) -> u32 {
    width(n, 1, false)
}

fn value_word(value: Option<usize>) -> u32 {
    value.map_or(u32::MAX, |v| width(v, 1, true))
}

// K reports wrap via the reduced total. Use Rust's active overflow
// policy for the panic, before publishing any part of the update.
fn publish(previous: u64, total: u64) -> u64 {
    let _ = 0u64 - u64::from(total < previous);
    total
}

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
        {
            let before = self.work[_kind].get();
            let after = k::sw_rows_count(before, u64::try_from(_n).unwrap()).unwrap();
            self.work[_kind].set(publish(before, after));
        }
    }
    fn seed(&self) -> u8 {
        #[cfg(test)]
        return self.seeded;
        #[cfg(not(test))]
        return 0;
    }
    pub(crate) fn max_key(&self) -> usize {
        k::sw_rows_max_key(word(self.key_lengths.len())).unwrap() as usize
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
        let open = usize::try_from(self.room_state[1]).unwrap();
        let available = self.buffers.get(open).map_or(0, |b| b.capacity() - b.len());
        let index = k::sw_rows_room(
            &mut self.room_state,
            word(size),
            word(self.buffers.len()),
            word(available),
        )
        .unwrap();
        assert_ne!(index, u32::MAX);
        if index as usize == self.buffers.len() {
            self.buffers.push(Vec::with_capacity(
                usize::try_from(self.room_state[2]).unwrap(),
            ));
        }
        index as usize
    }
    fn handle(&mut self, index: usize, key: usize, value: Option<usize>, replay: bool) -> [u32; 6] {
        let mut row = [0; 6];
        let mut stats = [self.entries, u64::try_from(self.longest).unwrap()];
        let buffer = self.buffers.get(index);
        let end = word(buffer.map_or(0, Vec::len));
        let (index, key, value) = (word(index), word(key), value_word(value));
        let ok = if replay {
            k::sw_rows_replay(
                &mut stats,
                buffer.is_some(),
                index,
                end,
                key,
                value,
                &mut row,
            )
        } else {
            k::sw_rows_handle(&mut stats, index, end, key, value, &mut row)
        }
        .unwrap();
        self.entries = publish(self.entries, stats[0]);
        self.longest = usize::try_from(stats[1]).unwrap();
        assert!(ok, "invalid row buffer or tail");
        row
    }
    pub(crate) fn apply(&mut self, key: &[u8], value: Option<&[u8]>) {
        let size = usize::try_from(
            k::sw_rows_size(word(key.len()), value_word(value.map(<[u8]>::len))).unwrap(),
        )
        .unwrap();
        let index = self.room(size);
        let b = &mut self.buffers[index];
        let pos = b.len();
        let end = pos.checked_add(size).unwrap();
        word(end);
        b.resize(end, 0);
        assert!(k::sw_rows_apply(key, value.unwrap_or_default(), &mut b[pos..]).unwrap());
        let h = self.handle(index, key.len(), value.map(|v| v.len()), false);
        self.link(h);
    }
    pub(crate) fn gather(&mut self, index: usize, key: usize, value: Option<usize>) {
        let mut h = self.handle(index, key, value, true);
        if self.seed() == 3 {
            return self.link(h);
        }
        let stored = self.edit(&h).0;
        assert!(k::sw_rows_gather(stored, &mut h).unwrap());
        self.count(MOVES, 1);
        width(self.gathered.len().checked_add(1).unwrap(), 6, false);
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
        width(n, 1024, false);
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
        assert_ne!(n, u32::MAX);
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
        self.count(
            COMPARES,
            usize::try_from(k::sw_rows_work(&s, false).unwrap()).unwrap(),
        );
        self.count(
            MOVES,
            usize::try_from(k::sw_rows_work(&s, true).unwrap()).unwrap(),
        );
        src.truncate(s[15] as usize);
        src
    }
    pub(crate) fn order(&mut self) {
        if self.seed() == 3 {
            return;
        }
        let src = self.merged();
        let count = k::sw_rows_leaf_count(width(src.len(), 6, false)).unwrap() as usize;
        let prior = self.leaves.len();
        let pages = prior.checked_add(count).unwrap();
        width(pages, 1024, false);
        self.leaves.reserve_exact(count);
        self.handles.reserve_exact(256 * count);
        self.leaves.resize(pages, [0; 2]);
        self.handles.resize(pages * 256, [0; 4]);
        let mut stats = [
            self.put_bytes,
            u64::try_from(self.key_lengths.len()).unwrap(),
            u64::try_from(prior).unwrap(),
        ];
        assert!(k::sw_rows_order(
            src.as_flattened(),
            self.handles.as_flattened_mut(),
            self.leaves.as_flattened_mut(),
            &mut stats
        )
        .unwrap());
        self.put_bytes = stats[0];
        self.count(MOVES, usize::try_from(stats[2]).unwrap());
        self.key_lengths
            .resize(usize::try_from(stats[1]).unwrap(), 0);
        let n = k::sw_rows_histogram(src.as_flattened(), &mut self.key_lengths).unwrap();
        assert_ne!(n, u32::MAX);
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
                1 => (word(self.leaves.len()), 0),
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
