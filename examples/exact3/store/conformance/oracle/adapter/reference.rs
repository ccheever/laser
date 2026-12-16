use super::*;
use exact_store_api::Space;
use std::cell::RefCell;

pub struct Directory {
    reg: RefCell<[u64; 2]>,
    leases: RefCell<[u64; 10]>,
    db: RefCell<Vec<u8>>,
    changes: RefCell<Vec<u8>>,
    stage: RefCell<Vec<u8>>,
}

impl Default for Directory {
    fn default() -> Self {
        Self {
            reg: Default::default(),
            leases: Default::default(),
            db: RefCell::new(vec![0; 256]),
            changes: RefCell::new(Vec::new()),
            stage: RefCell::new(Vec::new()),
        }
    }
}
pub struct Handle<'a>(&'a Directory, u64);
impl Directory {
    pub fn open(&self, _: &Path, epoch: u64) -> Result<Handle<'_>, Refusal> {
        let token = sc_k::sc_open(
            &mut *self.reg.borrow_mut(),
            &mut *self.leases.borrow_mut(),
            &mut self.db.borrow_mut(),
            epoch,
        )
        .unwrap();
        if token == 0 {
            return Err(Refusal::Full);
        }
        Ok(Handle(self, token))
    }
    pub fn close(&self, h: Handle<'_>) -> Result<(), Refusal> {
        match sc_k::sc_close(&mut *self.leases.borrow_mut(), h.1).unwrap() {
            0 => Ok(()),
            _ => Err(Refusal::Busy),
        }
    }
}
fn pack(packet: &mut Vec<u8>, bytes: &[u8]) -> Result<(), Refusal> {
    let n = u32::try_from(bytes.len()).map_err(|_| Refusal::BatchOutOfBounds)?;
    if packet.len() as u64 + 4 + u64::from(n) > u64::from(u32::MAX) {
        return Err(Refusal::BatchOutOfBounds);
    }
    packet.extend(n.to_le_bytes());
    packet.extend(bytes);
    Ok(())
}
impl Handle<'_> {
    pub fn prepare(&self, ops: &[Operation]) -> Result<Vec<u8>, Refusal> {
        let mut packet = Vec::new();
        let mut credit = [0];
        for (i, op) in ops.iter().enumerate() {
            let (key, bytes) = match op {
                Operation::Put(k, v) => (k, v.len()),
                Operation::Delete(k) => (k, 0),
            };
            u32::try_from(key.len()).map_err(|_| Refusal::KeyOutOfBounds { bytes: key.len() })?;
            let status = sc_k::sc_batch_entry(&mut credit, i == 0, key, bytes as u64).unwrap();
            match status {
                0 => (),
                1 => return Err(Refusal::KeyOutOfBounds { bytes: key.len() }),
                2 => return Err(Refusal::ReservedKey),
                _ => return Err(Refusal::BatchOutOfBounds),
            }
            match op {
                Operation::Put(k, v) => {
                    pack(&mut packet, k)?;
                    pack(&mut packet, v)?;
                }
                Operation::Delete(k) => {
                    pack(&mut packet, k)?;
                    packet.extend(u32::MAX.to_le_bytes());
                }
            }
        }
        Ok(packet)
    }
    pub fn send(&mut self, packet: &[u8]) -> Result<(), Refusal> {
        u32::try_from(packet.len()).map_err(|_| Refusal::BatchOutOfBounds)?;
        let mut d = [0; 2];
        let r = self.0;
        // A wire entry has eight header bytes and a packed entry has six.
        // Old bytes plus the entire packet cover any merge, even with no overlap.
        let used = u32::try_from(r.reg.borrow()[0]).map_err(|_| Refusal::Full)?;
        let need = sc_k::sc_loan(used, packet.len() as u32).unwrap() as usize;
        for (loan, size) in [(&r.db, need), (&r.stage, need), (&r.changes, packet.len())] {
            let mut buf = loan.borrow_mut();
            if buf.len() < size {
                let extra = size - buf.len();
                buf.try_reserve(extra).map_err(|_| Refusal::Full)?;
                buf.resize(size, 0);
            }
        }
        match sc_k::sc_commit(
            &mut *r.reg.borrow_mut(),
            &*r.leases.borrow(),
            &mut r.db.borrow_mut(),
            self.1,
            packet,
            &mut r.changes.borrow_mut(),
            &mut r.stage.borrow_mut(),
            &mut d,
        )
        .unwrap()
        {
            0 => Ok(()),
            4 => Err(Refusal::Superseded {
                requested: d[0],
                recorded: d[1],
            }),
            6 => Err(Refusal::Full),
            5 => Err(Refusal::Busy),
            _ => Err(Refusal::BatchOutOfBounds),
        }
    }
}
impl Store for Handle<'_> {
    fn get(&self, key: &[u8]) -> Result<Option<Value>, Refusal> {
        let r = self.0;
        let db = r.db.borrow();
        let mut offsets = [0; 2];
        let present = sc_k::sc_lookup(
            &*r.reg.borrow(),
            &*r.leases.borrow(),
            &db,
            self.1,
            key,
            &mut offsets,
        )
        .unwrap();
        Ok(present.then(|| db[offsets[0] as usize..offsets[1] as usize].to_vec()))
    }
    fn get_many(&self, keys: &[&[u8]]) -> Result<Vec<Option<Value>>, Refusal> {
        keys.iter().map(|k| self.get(k)).collect()
    }
    fn range(
        &self,
        range: Range<'_>,
        visit: &mut dyn FnMut(&[u8], &[u8]) -> bool,
    ) -> Result<(), Refusal> {
        fn endpoint(b: Bound<&[u8]>) -> (u32, &[u8]) {
            match b {
                Bound::Included(k) => (1, k),
                Bound::Excluded(k) => (2, k),
                Bound::Unbounded => (0, &[]),
            }
        }
        let (a, lo) = endpoint(range.lo);
        let (b, hi) = endpoint(range.hi);
        let r = self.0;
        let db = r.db.borrow();
        // Each live row occupies at least a six-byte header and a key byte.
        let capacity = range.limit.min(r.reg.borrow()[0] as usize / 7);
        let mut offsets = Vec::new();
        offsets
            .try_reserve(3 * capacity)
            .map_err(|_| Refusal::Full)?;
        offsets.resize(3 * capacity, 0);
        let n = sc_k::sc_rows(
            &*r.reg.borrow(),
            &mut *r.leases.borrow_mut(),
            &db,
            self.1,
            lo,
            hi,
            a,
            b,
            u32::try_from(capacity).map_err(|_| Refusal::Full)?,
            range.reverse,
            &mut offsets,
        )
        .unwrap();
        if n == u32::MAX {
            return Err(Refusal::Full);
        }
        for row in offsets[..3 * n as usize].chunks_exact(3) {
            let start = row[0] as usize;
            let mid = row[1] as usize;
            let end = row[2] as usize;
            if !visit(&db[start..mid], &db[mid..end]) {
                break;
            }
        }
        Ok(())
    }
    fn commit(&mut self, batch: &Batch, _: Durability) -> Result<(), Refusal> {
        let mut packet = Vec::new();
        for (k, v) in batch.entries() {
            pack(&mut packet, k)?;
            match v {
                Some(b) => pack(&mut packet, b)?,
                None => packet.extend(u32::MAX.to_le_bytes()),
            }
        }
        self.send(&packet)
    }
    fn maintain(&mut self) -> Result<bool, Refusal> {
        Ok(sc_k::sc_model_maintain().unwrap())
    }
    fn space(&self) -> Result<Space, Refusal> {
        let mut sizes = [0; 2];
        assert!(sc_k::sc_model_space(&mut sizes).unwrap());
        Ok(Space {
            disk: sizes[0],
            reclaimable: sizes[1],
            allowance: None,
        })
    }
}
