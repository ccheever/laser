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

// The generated ABI accepts u32 slice lengths. A writer still receives
// one contiguous borrow, even if its backing crosses several K loans.
fn transfer(dst: &mut [u8], src: &[u8]) {
    transfer_parts(dst, src, u32::MAX);
}
fn transfer_parts(dst: &mut [u8], src: &[u8], cap: u32) {
    let mut at = 0;
    while at < dst.len() {
        let mut p = [0u64; 4];
        assert!(
            k::rc_storage_piece(dst.len() as u64, at as u64, src.len() as u64, cap, &mut p)
                .unwrap()
        );
        assert!(
            k::rc_storage_transfer(
                &mut dst[at..p[0] as usize],
                &src[p[1] as usize..p[2] as usize],
                p[3] as u32
            )
            .unwrap()
        );
        at = p[0] as usize;
    }
}

impl Mirror {
    pub fn new(fill: &[u8]) -> Mirror {
        let state = k::rc_storage_mirror(fill.len() as u64, 0, false).unwrap();
        assert_ne!(
            state.root, 0,
            "an element is a positive multiple of four bytes"
        );
        assert_eq!(state.stride, fill.len() as u64);
        let mut held = vec![0; fill.len()];
        transfer(&mut held, fill);
        Mirror {
            state,
            fill: held,
            data: vec![],
            runs: vec![],
        }
    }

    pub fn of(stride: usize, data: Vec<u8>) -> Mirror {
        let state = k::rc_storage_mirror(stride as u64, data.len() as u64, true).unwrap();
        let fill = vec![0; stride];
        Mirror {
            state,
            fill,
            data,
            runs: vec![],
        }
    }

    fn prepare(
        &mut self,
        start: u32,
        count: u32,
        write: bool,
    ) -> (k::RcDirtyRun, std::ops::Range<usize>) {
        let mut bounds = [0; 3];
        let mut next = self.state;
        let ticket = k::rc_storage_window(&mut next, start, count, write, &mut bounds).unwrap();
        assert!(ticket.first <= ticket.end);
        assert_eq!(Some(ticket.end), start.checked_add(count));
        let old = self.data.len();
        self.data.resize(next.bytes.try_into().unwrap(), 0);
        let (prefix, zeros) = self.data.split_at_mut(bounds[2] as usize);
        transfer(&mut prefix[old..], &self.fill);
        transfer(zeros, &[]);
        self.state = next;
        (ticket, bounds[0] as usize..bounds[1] as usize)
    }

    pub fn reserve(&mut self, len: u32) {
        self.prepare(len, 0, false);
    }
    pub fn stride(&self) -> usize {
        self.state.stride as usize
    }
    pub fn byte_len(&self) -> u64 {
        self.state.bytes
    }
    pub fn len(&self) -> u32 {
        assert_ne!(self.state.stride, 0);
        self.state.elements
    }

    fn copy(&mut self, index: u32, src: &[u8], single: bool) -> u64 {
        let n = k::rc_storage_count(&self.state, src.len() as u64, single).unwrap();
        self.write_run(
            index,
            n.try_into().expect("an element of another size"),
            |dst| {
                assert_eq!(dst.len(), src.len());
                transfer(dst, src);
            },
        )
    }

    pub fn set(&mut self, index: u32, src: &[u8]) -> u64 {
        self.copy(index, src, true)
    }
    pub fn set_slice(&mut self, index: u32, src: &[u8]) -> u64 {
        self.copy(index, src, false)
    }
    pub fn write_run(&mut self, start: u32, count: u32, write: impl FnOnce(&mut [u8])) -> u64 {
        let (ticket, range) = self.prepare(start, count, true);
        write(&mut self.data[range]);
        self.runs.resize(self.state.dirty as usize + 1, 0);
        let charge = k::rc_storage_mark(&mut self.state, &mut self.runs, ticket).unwrap();
        assert_ne!(charge, u64::MAX);
        charge
    }
    fn view(&self, start: u32, end: u32, single: bool) -> Option<&[u8]> {
        let mut p = [0; 2];
        k::rc_storage_bytes(&self.state, start, end, single, &mut p)
            .unwrap()
            .then(|| &self.data[p[0] as usize..p[1] as usize])
    }
    pub fn get(&self, index: u32) -> &[u8] {
        self.view(index, 0, true).unwrap_or(&self.fill)
    }
    pub fn bytes(&self, start: u32, end: u32) -> &[u8] {
        self.view(start, end, false).unwrap()
    }
    pub fn truncate(&mut self, len: u32) {
        assert!(k::rc_storage_shrink(&mut self.state, len).unwrap());
        self.data.truncate(self.state.bytes as usize);
    }
    pub fn drain(&mut self, mut upload: impl FnMut(u32, &[u8])) {
        // An empty K-published prefix needs neither a loan nor an acknowledgement.
        if self.state.dirty == 0 {
            return;
        }
        self.len();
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
        self.len();
    }
    pub fn replay(&mut self, arrived: Option<&Dirty>) {
        let words = arrived.map_or(&[][..], |d| &d.runs[..d.used as usize]);
        self.runs.resize(words.len().max(1), 0);
        assert!(
            k::rc_mirror_replay(&mut self.state, &mut self.runs, words, arrived.is_some()).unwrap()
        );
        if arrived.is_none() {
            self.len();
        }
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
