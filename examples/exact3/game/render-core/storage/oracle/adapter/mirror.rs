// Exclusive backing loans for the K descriptor. Rust retains callback types.
use crate::rc_native as k;

#[derive(Clone, Default)]
pub(crate) struct Dirty {
    runs: Vec<u64>,
    used: u32,
}

impl Dirty {
    pub fn mark(&mut self, start: u32, end: u32) {
        self.runs.resize(self.used as usize + 1, 0);
        self.used = k::rc_dirty_mark(&mut self.runs, self.used, start, end).unwrap();
        assert_ne!(self.used, u32::MAX);
    }
}

#[derive(Clone)]
pub(crate) struct Mirror {
    state: k::RcMirror,
    fill: Vec<u8>,
    data: Vec<u8>,
    runs: Vec<u64>,
}

fn range(word: u64) -> std::ops::Range<usize> {
    assert_ne!(word, u64::MAX);
    (word >> 32) as usize..word as u32 as usize
}

impl Mirror {
    pub fn new(fill: &[u8]) -> Mirror {
        let mut held = vec![0; fill.len()];
        let state = k::rc_mirror_new(1, fill, &mut held).unwrap();
        assert_ne!(
            state.stride, 0,
            "an element is a positive multiple of four bytes"
        );
        Mirror {
            state,
            fill: held,
            data: vec![],
            runs: vec![],
        }
    }

    pub fn of(stride: usize, data: Vec<u8>) -> Mirror {
        let mut fill = vec![0; stride];
        let state = k::rc_mirror_of(
            1,
            stride.try_into().unwrap(),
            data.len().try_into().unwrap(),
            &mut fill,
        )
        .unwrap();
        Mirror {
            state,
            fill,
            data,
            runs: vec![],
        }
    }

    fn loan(&mut self, start: u32, count: u32) {
        // Reuse the current loan for an already published subrange.
        // K still checks both the operation and the backing before writes.
        if start <= self.state.elements && count <= self.state.elements - start {
            return;
        }
        let needed = k::rc_mirror_required(&self.state, start, count).unwrap();
        self.data
            .resize(needed.try_into().expect("mirror backing address space"), 0);
    }
    pub fn reserve(&mut self, len: u32) {
        self.loan(len, 0);
        let t = k::rc_mirror_prepare(&mut self.state, &mut self.data, &self.fill, len, 0, false)
            .unwrap();
        assert_eq!(t.end, len);
    }
    pub fn stride(&self) -> usize {
        self.state.stride as usize
    }
    pub fn byte_len(&self) -> u64 {
        self.state.bytes
    }
    pub fn len(&self) -> u32 {
        self.state.elements
    }

    pub fn set(&mut self, index: u32, src: &[u8]) -> u64 {
        self.loan(index, 1);
        self.runs.resize(self.state.dirty as usize + 1, 0);
        k::rc_mirror_set(
            &mut self.state,
            &mut self.data,
            &mut self.runs,
            &self.fill,
            index,
            src,
        )
        .unwrap()
        .try_into()
        .expect("an element of another size")
    }
    pub fn set_slice(&mut self, start: u32, src: &[u8]) -> u64 {
        let n = k::rc_mirror_count(&self.state, src.len().try_into().unwrap()).unwrap();
        self.loan(start, n.try_into().unwrap());
        self.runs.resize(self.state.dirty as usize + 1, 0);
        k::rc_mirror_set_slice(
            &mut self.state,
            &mut self.data,
            &mut self.runs,
            &self.fill,
            start,
            src,
        )
        .unwrap()
        .try_into()
        .unwrap()
    }
    pub fn write_run(&mut self, start: u32, count: u32, write: impl FnOnce(&mut [u8])) -> u64 {
        self.loan(start, count);
        let t = k::rc_mirror_prepare(
            &mut self.state,
            &mut self.data,
            &self.fill,
            start,
            count,
            true,
        )
        .unwrap();
        let dst = k::rc_mirror_range(&self.state, start, t.end).unwrap();
        write(&mut self.data[range(dst)]);
        self.runs.resize(self.state.dirty as usize + 1, 0);
        k::rc_mirror_commit(&mut self.state, &mut self.runs, t)
            .unwrap()
            .try_into()
            .unwrap()
    }
    pub fn get(&self, index: u32) -> &[u8] {
        match k::rc_mirror_get(&self.state, index).unwrap() {
            u64::MAX => &self.fill,
            span => &self.data[range(span)],
        }
    }
    pub fn bytes(&self, start: u32, end: u32) -> &[u8] {
        &self.data[range(k::rc_mirror_range(&self.state, start, end).unwrap())]
    }
    pub fn truncate(&mut self, len: u32) {
        assert!(k::rc_mirror_truncate(&mut self.state, len).unwrap());
        self.data.truncate(self.state.bytes as usize);
    }
    pub fn drain(&mut self, mut upload: impl FnMut(u32, &[u8])) {
        // An empty K-published prefix needs neither a loan nor an acknowledgement.
        if self.state.dirty == 0 {
            return;
        }
        let n = k::rc_mirror_drain(&mut self.state, &mut self.runs).unwrap();
        for &word in &self.runs[..n as usize] {
            let span = k::rc_mirror_upload(&self.state, word).unwrap();
            if span != 0 {
                let start = (span >> 32) as u32;
                upload(start, self.bytes(start, span as u32));
            }
        }
        assert!(k::rc_mirror_uploaded(&mut self.state).unwrap());
    }
    pub fn mark_all(&mut self) {
        self.runs.resize(1, 0);
        assert!(k::rc_mirror_mark_all(&mut self.state, &mut self.runs).unwrap());
    }
    pub fn replay(&mut self, arrived: Option<&Dirty>) {
        let words = arrived.map_or(&[][..], |d| &d.runs[..d.used as usize]);
        self.runs.resize(words.len().max(1), 0);
        assert!(
            k::rc_mirror_replay(&mut self.state, &mut self.runs, words, arrived.is_some()).unwrap()
        );
    }
}

pub(crate) fn capacity(needed: u32) -> u32 {
    let n = k::rc_mirror_capacity(needed).unwrap();
    assert_ne!(
        n, 0,
        "attempt to calculate the next power of two with overflow"
    );
    n
}
