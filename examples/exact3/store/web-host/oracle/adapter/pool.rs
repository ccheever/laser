use kbridge::ffi as k;
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Seed {
    Sound,
    UnflushedUnit,
    UnitOverStaleBytes,
    FreedByUnit,
    UncheckedUnit,
    ReusesHeld,
    SecondUnit,
    HandsOutFirst,
    Unclaimed,
    Unchecked,
    ExtraCall,
    ReadsManifestsTwice,
    UnalignedPieces,
    AsksLength,
    GrowsInventory,
    TrustsLength,
    LengthAfterFlush,
    NewByFiles,
}
use exact_store_api::{Epoch, Refusal};
use exact_store_files::{
    FileInventory, FileLayer, FileNumber, FileRequests, Refusal as FileRefusal,
};
use exact_store_web::{Host, LeasePolicy, OpenFailure, WebDirectory, WebStore};
use std::{cell::RefCell, path::Path, rc::Rc, vec, vec::Vec};
pub(crate) const UNIT: usize = 4096;
pub(crate) const FILES: usize = 12;
pub(crate) const PIECE: usize = 1 << 20;
pub(crate) struct Asked<'a>(pub &'a [FileNumber], pub &'a [FileNumber]);
impl FileRequests for Asked<'_> {
    fn needed(&self) -> &[u32] {
        self.1
    }
    fn finished(&self) -> &[u32] {
        self.0
    }
}

pub(crate) fn failed(e: FileRefusal) -> Refusal {
    let (code, reason) = match e {
        FileRefusal::NoSpace => (3, None),
        FileRefusal::Host(s) => (4, Some(s)),
        #[cfg(not(target_arch = "wasm32"))]
        FileRefusal::AccessDenied(s) => (5, Some(s)),
        _ => (1, None),
    };
    match k::wh_failed(code).unwrap() {
        6 => Refusal::Full,
        7 => Refusal::HostFailure(reason.unwrap()),
        8 => Refusal::HostFailure("a pool file is missing or short".into()),
        _ => unreachable!(),
    }
}
struct State<F> {
    raw: F,
    c: [u64; 4],
    slots: Vec<u64>,
    lengths: Vec<u64>,
}
pub struct Pool<F>(Rc<RefCell<State<F>>>);
impl<F> Clone for Pool<F> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}
impl<F> Pool<F> {
    pub(crate) fn new(raw: F, piece: usize) -> Self {
        Self(Rc::new(RefCell::new(State {
            raw,
            c: [0, piece as u64, 0, 0],
            slots: Vec::new(),
            lengths: Vec::new(),
        })))
    }
    pub(crate) fn seed(&self, s: Seed) {
        self.0.borrow_mut().c[0] = s as u64
    }
    pub(crate) fn held(&self) -> u64 {
        let s = self.0.borrow();
        k::wh_inventory(&s.c, &s.slots, &s.lengths, &mut [], 0, 0).unwrap()
    }
    pub(crate) fn records(&self) -> Vec<Option<u64>> {
        let s = self.0.borrow();
        (0..s.c[3] as usize)
            .map(|i| {
                (k::wh_inventory(&s.c, &s.slots, &s.lengths, &mut [], 2, i as u32).unwrap() == 0)
                    .then_some(s.lengths[i])
            })
            .collect()
    }
    fn directory(
        &self,
        j: &mut [u64],
        destroy: bool,
        epoch: u64,
        recorded: Option<u64>,
        first: Option<u32>,
        busy: bool,
    ) -> u32 {
        let s = self.0.borrow();
        k::wh_directory(
            &s.c,
            &s.slots,
            &s.lengths,
            j,
            destroy,
            epoch,
            recorded.unwrap_or_default(),
            recorded.is_some(),
            first.is_some(),
            first.unwrap_or_default(),
            busy,
        )
        .unwrap()
    }
}
impl<F> FileInventory for Pool<F> {
    fn present(&self) -> Vec<u32> {
        let s = self.0.borrow();
        let mut dst = vec![0; s.slots.len() + 2];
        let used = k::wh_inventory(&s.c, &s.slots, &s.lengths, &mut dst, 1, 0).unwrap();
        dst.truncate(used as usize);
        dst
    }
}
impl<F: FileLayer> Pool<F> {
    pub(crate) fn scan(&self, files: usize) -> Result<(), Refusal> {
        let State {
            raw,
            c,
            slots,
            lengths,
        } = &mut *self.0.borrow_mut();
        let mut j = [0; 3];
        let mut unit = [0; UNIT];
        let mut length = 0;
        loop {
            match k::wh_scan(c, slots, lengths, files as u32, &mut j, &unit, length).unwrap() {
                0 => return Ok(()),
                1 => length = raw.len(j[1] as u32).map_err(failed)?,
                2 => raw.read(j[1] as u32, 0, &mut unit).map_err(failed)?,
                cmd @ (6 | 7) => {
                    for v in [&mut *slots, &mut *lengths] {
                        let n = j[2] as usize;
                        if cmd == 6 {
                            v.reserve_exact(n - v.len())
                        }
                        v.resize(n, 0);
                    }
                }
                8 => continue,
                9 => {
                    return Err(Refusal::UnsupportedFormat {
                        version: j[2] as u32,
                    })
                }
                10 => {
                    return Err(Refusal::CannotRecover(
                        "two pool files hold one file number".into(),
                    ))
                }
                _ => unreachable!(),
            }
        }
    }
    pub(crate) fn serve<S: FileRequests>(
        &self,
        accepted: bool,
        store: &mut S,
        steps: usize,
        claim: impl FnOnce(&mut S) -> Result<(), Refusal>,
    ) -> Result<bool, Refusal> {
        let mut claim = Some(claim);
        let mut j = [0; 5];
        let mut buf = [0; UNIT];
        let mut result = Ok(());
        loop {
            let cmd = {
                let State {
                    c, slots, lengths, ..
                } = &mut *self.0.borrow_mut();
                k::wh_serve(
                    c,
                    slots,
                    lengths,
                    &mut j,
                    accepted,
                    steps as u64,
                    store.finished(),
                    store.needed(),
                    &mut buf,
                    result.is_err(),
                )
                .unwrap()
            };
            let file = j[1] as u32;
            result = match cmd {
                0 => return Ok(false),
                1 => return Ok(true),
                2 => {
                    claim.take().unwrap()(store)?;
                    continue;
                }
                3 => self.0.borrow_mut().raw.write(file, 0, &buf),
                4 => self.0.borrow_mut().raw.truncate(file, 0),
                5 => return Err(Refusal::Busy),
                6 => self.0.borrow_mut().raw.flush(file),
                7 => return Err(failed(result.unwrap_err())),
                _ => unreachable!(),
            };
        }
    }
    pub(crate) fn open<H: Host<Files = Self> + 'static, L: LeasePolicy>(
        &self,
        dir: &WebDirectory<H, L>,
        files: usize,
        epoch: Epoch,
        steps: usize,
    ) -> Result<(WebStore<Self, L::Guard>, Result<bool, Refusal>, bool), OpenFailure> {
        let mut j = [0; 3];
        let mut read = None;
        let mut first = None;
        let mut recorded = None;
        let mut busy = false;
        let mut store = None;
        loop {
            match self.directory(&mut j, false, epoch, recorded, first, busy) {
                1 => self.scan(files)?,
                2 => {
                    let m = dir.read_manifests(Path::new(""))?;
                    recorded = m.epoch();
                    first = m.first_log();
                    read = Some(m)
                }
                3 => {
                    dir.read_manifests(Path::new(""))?;
                }
                4 => {
                    let held = self.present();
                    let debris = if j[2] != 0 { &held[2..] } else { &[] };
                    match self.serve(
                        true,
                        &mut Asked(debris, &[first.unwrap()]),
                        usize::MAX,
                        |_| Ok(()),
                    ) {
                        Err(Refusal::Busy) => busy = true,
                        other => {
                            other?;
                        }
                    }
                }
                5 => store = Some(dir.open_read(Path::new(""), epoch, read.take())?),
                8 => {
                    let mut s = store.take().unwrap();
                    let served = self.serve(true, &mut s, steps, |_| Ok(()));
                    return Ok((s, served, j[1] != 0));
                }
                9 => {
                    return Err(Refusal::CannotRecover(
                        "no pool file is free for the first log".into(),
                    )
                    .into())
                }
                _ => unreachable!(),
            }
        }
    }
    pub(crate) fn destroy<H: Host<Files = Self>, L: LeasePolicy>(
        &self,
        dir: &WebDirectory<H, L>,
        files: usize,
    ) -> Result<Result<bool, Refusal>, Refusal> {
        let mut j = [0; 3];
        let mut requests = None;
        loop {
            match self.directory(&mut j, true, 0, None, None, false) {
                1 => self.scan(files)?,
                6 => requests = Some(dir.destroy_checked(Path::new(""))?),
                7 => {
                    return Ok(self.serve(
                        true,
                        &mut Asked(requests.as_ref().unwrap().finished(), &[]),
                        usize::MAX,
                        |_| Ok(()),
                    ))
                }
                _ => unreachable!(),
            }
        }
    }
    fn io(
        &mut self,
        op: u32,
        file: u32,
        at: u64,
        src: &[u8],
        dst: &mut [u8],
    ) -> Result<u64, FileRefusal> {
        let State {
            c,
            raw,
            slots,
            lengths,
        } = &mut *self.0.borrow_mut();
        let mut j = [0; 6];
        let mut result = Ok(0);
        loop {
            let cmd = k::wh_io(
                c,
                slots,
                lengths,
                &mut j,
                op,
                file,
                at,
                src.len() as u64,
                result.as_ref().copied().unwrap_or_default(),
                result.is_err(),
            )
            .unwrap();
            let f = j[1] as u32;
            result = match cmd {
                0 => return Ok(j[5]),
                1 => raw.len(f),
                2 => raw.read(f, j[2], dst).map(|_| 0),
                3 => raw
                    .write(f, j[2], &src[j[3] as usize..][..j[4] as usize])
                    .map(|_| 0),
                4 => raw.truncate(f, j[2]).map(|_| 0),
                5 => raw.flush(f).map(|_| 0),
                6 => return Err(FileRefusal::NotFound),
                7 => return result,
                _ => unreachable!(),
            }
        }
    }
}
impl<F: FileLayer> FileLayer for Pool<F> {
    fn len(&mut self, f: u32) -> Result<u64, FileRefusal> {
        self.io(1, f, 0, &[], &mut [])
    }
    fn read(&mut self, f: u32, a: u64, d: &mut [u8]) -> Result<(), FileRefusal> {
        self.io(2, f, a, &[], d).map(drop)
    }
    fn write(&mut self, f: u32, a: u64, b: &[u8]) -> Result<(), FileRefusal> {
        self.io(3, f, a, b, &mut []).map(drop)
    }
    fn truncate(&mut self, f: u32, a: u64) -> Result<(), FileRefusal> {
        self.io(4, f, a, &[], &mut []).map(drop)
    }
    fn flush(&mut self, f: u32) -> Result<(), FileRefusal> {
        self.io(5, f, 0, &[], &mut []).map(drop)
    }
}
