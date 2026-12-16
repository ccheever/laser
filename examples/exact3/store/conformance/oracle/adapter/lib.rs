#![forbid(unsafe_code)]

use exact_store_api::{
    Batch, Bound, Durability, Epoch, Operation, Range, Refusal, Store, StoreDirectory, Value,
};
#[cfg(test)]
use exact_store_memory::Directories;
mod reference;
use generate::{Generator, Step};
#[path = "../tests/named/mod.rs"]
mod answers;
mod generate;
#[path = "../tests/next/checks.rs"]
pub mod next;

pub use answers::{named_answers, same_epoch_answers};

use std::fmt::{self, Debug};
use std::path::Path;

#[derive(Debug)]
pub struct Difference {
    pub seed: u64,
    pub step: usize,
    pub operation: &'static str,
    pub detail: String,
}

impl fmt::Display for Difference {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (detail, tail) = self.detail.split_at(self.detail.floor_char_boundary(65536));
        let size = self
            .operation
            .len()
            .checked_add(64 + detail.len())
            .ok_or(fmt::Error)?;
        u32::try_from(size).map_err(|_| fmt::Error)?;
        let mut bytes = vec![0; size];
        let n = sc_k::sc_display(
            self.seed,
            self.step as u64,
            self.operation.as_bytes(),
            detail.as_bytes(),
            &mut bytes,
        )
        .unwrap();
        f.write_str(std::str::from_utf8(&bytes[..n as usize]).unwrap())?;
        f.write_str(tail)
    }
}

pub fn drive(
    factory: &impl StoreDirectory,
    dir: &Path,
    seed: u64,
    steps: usize,
) -> Result<(), Difference> {
    drive_with_batch(factory, dir, seed, steps, true, Batch::new)
}

/// Runs a two-handle read check. The adapter performs a batched read and commits
/// the supplied change on the writer after observing the first lookup.
pub fn drive_interleaved_many<R: Store, W: Store>(
    reader: &mut R,
    writer: W,
    read: impl FnOnce(&mut R, &[&[u8]], W, Batch) -> Result<Vec<Option<Value>>, Refusal>,
) -> Result<(), Difference> {
    let check = Check { seed: 0, step: 0 };
    let mut p = [0; 7];
    assert!(sc_k::sc_interleave(&mut p).unwrap());
    let batch = |a, b| {
        Batch::new([
            Operation::Put(vec![p[0]], vec![a]),
            Operation::Put(vec![p[1]], vec![b]),
        ])
    };
    let mut before = None;
    let mut after = None;
    let mut found = None;
    let mut callback = Some((read, writer));
    let keys: [&[u8]; 3] = [&p[0..1], &p[1..2], &p[2..3]];
    let snapshot = |latest| {
        let mut v = [0; 3];
        assert!(sc_k::sc_snapshot(latest, &p, &mut v).unwrap());
        v.map(|b| Some(vec![b])).to_vec()
    };
    for op in Requests::new(8) {
        match op {
            16 => before = Some(check.accept("batch", batch(p[3], p[4]))?),
            17 => after = Some(check.accept("batch", batch(p[5], p[6]))?),
            18 => check.accept(
                "write before read",
                reader.commit(before.as_ref().unwrap(), Durability::Strict),
            )?,
            19 => {
                let (read, writer) = callback.take().unwrap();
                found = Some(check.accept(
                    "snapshot read",
                    read(reader, &keys, writer, after.take().unwrap()),
                )?);
            }
            20 => check.equal(
                "after interleaved write",
                Ok(snapshot(true)),
                reader.get_many(&keys),
            )?,
            21 => check.equal(
                "interleaved get_many",
                snapshot(false),
                found.take().unwrap(),
            )?,
            _ => unreachable!(),
        }
    }
    Ok(())
}

struct Requests(u32, u32);
impl Requests {
    fn new(tag: u32) -> Self {
        Self(tag, 0)
    }
}
impl Iterator for Requests {
    type Item = u32;
    fn next(&mut self) -> Option<u32> {
        self.1 = sc_k::sc_request(self.0, self.1, false, 0, 0, 0).unwrap();
        (self.1 != 0).then_some(self.1)
    }
}

const ALL: Range<'static> = Range {
    lo: Bound::Unbounded,
    hi: Bound::Unbounded,
    limit: usize::MAX,
    reverse: false,
};
type Rows = Vec<(Vec<u8>, Vec<u8>)>;
type Answers = Vec<Option<Value>>;
type VisitorReads = Vec<(Vec<u8>, Vec<u8>, Answers)>;

#[derive(Default)]
struct Tape {
    pages: Vec<Vec<u8>>,
    page_rows: u32,
    bytes: Vec<u8>,
    progress: [u32; 2],
    error: Option<Refusal>,
}
impl Tape {
    fn append(&mut self, key: &[u8], value: &[u8], reply: Result<Vec<u8>, Refusal>) {
        let data = reply.as_deref().unwrap_or_default();
        let row = 12 + key.len() + value.len() + data.len();
        // Page breaks never split a row. K receives local offsets and a
        // one-based row within the current page. The visitor sees the full count.
        if self.progress[0] != 0 && self.progress[0] as usize + row > 65536 {
            self.pages.push(std::mem::take(&mut self.bytes));
            self.progress[0] = 0;
            self.page_rows = 0;
        }
        let size = self.progress[0] as usize + row;
        if u32::try_from(size).is_err() {
            if self.error.is_none() {
                self.error = Some(Refusal::Full);
                self.progress[1] = self.page_rows + 1;
            }
            return;
        }
        self.bytes.resize(size, 0);
        let n = self.page_rows + 1;
        match sc_k::sc_collect(
            &mut self.progress,
            &mut self.bytes,
            n,
            key,
            value,
            data,
            reply.is_ok(),
        )
        .unwrap()
        {
            1 => self.page_rows = n,
            3 => (),
            2 => self.error = reply.err(),
            _ => unreachable!(),
        }
    }
    fn finish<T>(
        self,
        outer: Result<(), Refusal>,
        convert: impl Fn(&[u8], &[u8], &[u8]) -> T,
    ) -> Result<Vec<T>, Refusal> {
        match sc_k::sc_end_visit(&self.progress, outer.is_ok()).unwrap() {
            1 => return Err(outer.unwrap_err()),
            2 => return Err(self.error.unwrap()),
            _ => (),
        }
        let mut rows = Vec::new();
        for bytes in self
            .pages
            .iter()
            .map(Vec::as_slice)
            .chain(std::iter::once(&self.bytes[..self.progress[0] as usize]))
        {
            let mut pos = 0;
            while (pos as usize) < bytes.len() {
                let mut offsets = [0; 4];
                assert!(sc_k::sc_decode(bytes, pos, &mut offsets).unwrap());
                let [a, b, c, d] = offsets.map(|i| i as usize);
                rows.push(convert(&bytes[a..b], &bytes[b..c], &bytes[c..d]));
                pos = offsets[3];
            }
        }
        Ok(rows)
    }
}
fn unpack_answers(mut src: &[u8]) -> Answers {
    fn size(src: &mut &[u8]) -> usize {
        let (word, rest) = src.split_at(8);
        *src = rest;
        u64::from_le_bytes(word.try_into().unwrap()) as usize
    }
    let count = size(&mut src);
    (0..count)
        .map(|_| {
            let (&present, rest) = src.split_first().unwrap();
            src = rest;
            if present == 0 {
                return None;
            }
            let n = size(&mut src);
            let (value, rest) = src.split_at(n);
            src = rest;
            Some(value.to_vec())
        })
        .collect()
}

fn rows(store: &impl Store, range: Range<'_>, limit: usize) -> Result<Rows, Refusal> {
    let mut tape = Tape::default();
    let mut n = 0u64;
    let outer = store.range(range, &mut |k, v| {
        n += 1;
        tape.append(k, v, Ok(Vec::new()));
        sc_k::sc_visitor(false, true, true, n, limit as u64).unwrap() == 1
    });
    tape.finish(outer, |k, v, _| (k.to_vec(), v.to_vec()))
}

#[derive(Default)]
struct KeyLoans(Vec<KeyPage>);

struct KeyPage {
    cursor: [u32; 2],
    spans: Vec<u32>,
    bytes: Vec<u8>,
}
impl KeyPage {
    fn append(&mut self, k: &[u8]) -> bool {
        sc_k::sc_remember(&mut self.cursor, &mut self.spans, &mut self.bytes, k).unwrap()
    }
    fn keys(&self) -> impl Iterator<Item = &[u8]> {
        self.spans[..2 * self.cursor[0] as usize]
            .chunks_exact(2)
            .map(|p| &self.bytes[p[0] as usize..p[1] as usize])
    }
}
impl KeyLoans {
    fn append(&mut self, k: &[u8]) {
        // K publishes both offsets or leaves the page untouched. Retry a
        // short loan on fresh backing storage without losing earlier spans.
        if self.0.last_mut().is_some_and(|page| page.append(k)) {
            return;
        }
        let mut page = KeyPage {
            cursor: [0; 2],
            spans: vec![0; 512],
            bytes: vec![0; 4096.max(k.len())],
        };
        assert!(page.append(k));
        self.0.push(page);
    }
    fn keys(&self) -> Vec<&[u8]> {
        self.0.iter().flat_map(KeyPage::keys).collect()
    }
}

fn range_read(store: &impl Store, range: Range<'_>, limit: usize) -> Result<VisitorReads, Refusal> {
    let mut tape = Tape::default();
    let mut keys = KeyLoans::default();
    let mut index = 0u64;
    let outer = store.range(range, &mut |k, v| {
        keys.append(k);
        index += 1;
        let request = sc_k::sc_visitor(true, false, true, index, limit as u64).unwrap();
        if request != 2 {
            return false;
        }
        let reply = store.get_many(&keys.keys());
        let more = sc_k::sc_visitor(true, true, reply.is_ok(), index, limit as u64).unwrap();
        tape.append(k, v, reply.map(|v| v.packet()));
        more == 1
    });
    tape.finish(outer, |k, v, a| (k.to_vec(), v.to_vec(), unpack_answers(a)))
}

#[cfg(test)]
mod tests;
