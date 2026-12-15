use exact_store_api::*;
use std::{cell::RefCell, path::Path, rc::Rc};
type Args = [u64; 7];
#[link(name = "sm", kind = "static")]
extern "C" {
    fn laser_sm_call(
        state: Loan<u64>,
        db: Loan<u8>,
        leases: Loan<u64>,
        args: Loan<u64>,
        op: u32,
        x: Input<u8>,
        y: Input<u8>,
        dst: Loan<u8>,
        code: &mut u32,
    ) -> u32;
}

#[derive(Default)]
struct Storage {
    state: [u64; 4],
    db: Vec<u8>,
    leases: Vec<u64>,
}
#[derive(Default, Clone)]
pub struct Directories(Rc<RefCell<Storage>>);
pub struct Memory {
    dirs: Directories,
    token: u64,
}
fn batch_bytes(batch: &Batch) -> Vec<u8> {
    let mut bytes = Vec::new();
    for (key, v) in batch.entries() {
        bytes.extend((key.len() as u16).to_le_bytes());
        bytes.extend(v.map_or(u32::MAX, |v| v.len() as u32).to_le_bytes());
        bytes.extend(key);
        bytes.extend(v.unwrap_or_default());
    }
    bytes
}
impl Directories {
    fn call(&self, op: u32, a: &mut Args, x: &[u8], y: &[u8]) -> Result<Vec<u8>, Refusal> {
        let mut owner = self.0.borrow_mut();
        let Storage { state, db, leases } = &mut *owner;
        // Provision a disjoint loan large enough even if every row is new.
        let bound = state[0] as usize + x.len() + y.len() + 24;
        if matches!(op, 1..=3 | 6 | 7) && db.len() < bound {
            db.resize(bound, 0);
        }
        if matches!(op, 1..=3 | 6) {
            leases.resize((state[3] as usize).max(5), 0);
        }
        let size = match op {
            1..=3 => 32,
            6 | 7 => bound.max(32),
            8 | 11 => db.len() + 4,
            9 => x.len().saturating_mul(db.len() + 4).min(65536),
            _ => 0,
        };
        let mut dst = vec![0; size];
        loop {
            let mut code = 0;
            assert_eq!(
                unsafe {
                    laser_sm_call(
                        loan(state),
                        loan(db),
                        loan(leases),
                        loan(a),
                        op,
                        input(x),
                        input(y),
                        loan(&mut dst),
                        &mut code,
                    )
                },
                0
            );
            match code {
                0 => {
                    if matches!(op, 8 | 9 | 11) {
                        dst.truncate(a[1] as usize);
                    }
                    return Ok(dst);
                }
                1 => {
                    return Err(Refusal::KeyOutOfBounds {
                        bytes: a[1] as usize,
                    })
                }
                2 => return Err(Refusal::ReservedKey),
                4 => {
                    return Err(Refusal::Superseded {
                        requested: a[1],
                        recorded: a[2],
                    })
                }
                5 => return Err(Refusal::Busy),
                6 if op == 9 && dst.len() < u32::MAX as usize => {
                    dst.resize((dst.len() * 2).min(u32::MAX as usize), 0)
                }
                6 => return Err(Refusal::Full),
                13 => {
                    return Err(Refusal::CannotRecover(
                        String::from_utf8(dst[..a[1] as usize].to_vec()).unwrap(),
                    ))
                }
                _ => unreachable!(),
            }
        }
    }
    pub fn with_opened_durable(self, d: bool) -> Self {
        self.call(0, &mut [d as u64, 0, 0, 0, 0, 0, 0], &[], &[])
            .unwrap();
        self
    }
    #[cfg(test)]
    fn holds(&self, path: &Path) -> bool {
        let mut a = [0; 7];
        self.call(14, &mut a, path.as_os_str().as_encoded_bytes(), &[])
            .unwrap();
        a[1] != 0
    }
    fn handle(&self, token: u64) -> Memory {
        Memory {
            dirs: self.clone(),
            token,
        }
    }
}
impl StoreDirectory for Directories {
    type Handle = Memory;
    fn open(&self, path: &Path, e: u64) -> Result<Memory, Refusal> {
        let mut a = [0, e, 0, 0, 0, 0, 0];
        self.call(1, &mut a, path.as_os_str().as_encoded_bytes(), &[])?;
        Ok(self.handle(a[0]))
    }
    fn open_next(&self, path: &Path) -> Result<(Memory, u64), Refusal> {
        let mut a = [0; 7];
        self.call(2, &mut a, path.as_os_str().as_encoded_bytes(), &[])?;
        Ok((self.handle(a[0]), a[1]))
    }
    fn open_next_when(
        &self,
        path: &Path,
        admit: &mut Admission<'_>,
    ) -> Result<Option<(Memory, u64)>, Refusal> {
        let mut a = [0; 7];
        let dir = path.as_os_str().as_encoded_bytes();
        self.call(3, &mut a, dir, &[])?;
        while a[3] != 0 {
            // Keep the provisional lease in a drop guard across user code.
            let mut reader = self.handle(a[0]);
            let answer = if a[3] == 1 {
                admit(&EmptyStore)
            } else {
                admit(&reader)
            };
            let (tag, bytes) = match answer {
                OpenDecision::Reject => (0, vec![]),
                OpenDecision::Accept => (1, vec![]),
                OpenDecision::Commit(b) => (2, batch_bytes(&b)),
            };
            a[4] = tag;
            reader.token = 0;
            self.call(6, &mut a, dir, &bytes)?;
        }
        Ok((a[0] != 0).then(|| (self.handle(a[0]), a[1])))
    }
    fn close(&self, mut store: Memory) -> Result<(), Refusal> {
        store.release()
    }
    fn destroy(&self, dir: &Path) -> Result<(), Refusal> {
        self.call(4, &mut [0; 7], dir.as_os_str().as_encoded_bytes(), &[])
            .map(drop)
    }
}
impl Memory {
    fn args(&self) -> Args {
        [self.token, 0, 0, 0, 0, 0, 0]
    }
    fn release(&mut self) -> Result<(), Refusal> {
        if self.token != 0 {
            self.dirs.call(5, &mut self.args(), &[], &[])?;
            self.token = 0;
        }
        Ok(())
    }
    fn info(&self) -> Args {
        let mut a = self.args();
        self.dirs.call(13, &mut a, &[], &[]).unwrap();
        a
    }
}
impl Drop for Memory {
    fn drop(&mut self) {
        let _ = self.release();
    }
}
struct Cursor<'a>(&'a Directories, Args);
impl Drop for Cursor<'_> {
    fn drop(&mut self) {
        self.0.call(12, &mut self.1, &[], &[]).unwrap();
    }
}
fn decode(bytes: &[u8]) -> Vec<Option<Value>> {
    let mut tail = bytes;
    let mut out = Vec::new();
    while !tail.is_empty() {
        let n = u32::from_le_bytes(tail[..4].try_into().unwrap());
        tail = &tail[4..];
        if n == u32::MAX {
            out.push(None)
        } else {
            let (v, rest) = tail.split_at(n as usize);
            out.push(Some(v.to_vec()));
            tail = rest;
        }
    }
    out
}
fn bound(b: Bound<&[u8]>) -> (u64, &[u8]) {
    match b {
        Bound::Unbounded => (0, &[]),
        Bound::Included(k) => (1, k),
        Bound::Excluded(k) => (2, k),
    }
}
impl Store for Memory {
    fn opened_durable(&self) -> bool {
        self.info()[6] != 0
    }
    fn get(&self, key: &[u8]) -> Result<Option<Value>, Refusal> {
        Ok(decode(&self.dirs.call(8, &mut self.args(), key, &[])?)
            .pop()
            .unwrap())
    }
    fn get_many(&self, keys: &[&[u8]]) -> Result<Vec<Option<Value>>, Refusal> {
        let mut packed = Vec::new();
        for k in keys {
            packed.extend((k.len() as u32).to_le_bytes());
            packed.extend(*k);
        }
        Ok(decode(&self.dirs.call(
            9,
            &mut self.args(),
            &packed,
            &[],
        )?))
    }
    fn range(
        &self,
        r: Range<'_>,
        visit: &mut dyn FnMut(&[u8], &[u8]) -> bool,
    ) -> Result<(), Refusal> {
        let (low, x) = bound(r.lo);
        let (high, y) = bound(r.hi);
        let mut a = [
            self.token,
            low,
            high,
            r.limit.min(u32::MAX as usize) as u64,
            r.reverse as u64,
            0,
            0,
        ];
        self.dirs.call(10, &mut a, x, y)?;
        let mut cursor = Cursor(&self.dirs, a);
        loop {
            let row = self.dirs.call(11, &mut cursor.1, &[], &[])?;
            if row.is_empty() {
                break;
            }
            let n = u16::from_le_bytes(row[..2].try_into().unwrap()) as usize;
            let (k, v) = row[6..].split_at(n);
            if !visit(k, v) {
                break;
            }
        }
        Ok(())
    }
    fn commit(&mut self, b: &Batch, d: Durability) -> Result<(), Refusal> {
        let mut a = self.args();
        a[1] = d as u64;
        self.dirs.call(7, &mut a, &[], &batch_bytes(b)).map(drop)
    }
    fn maintain(&mut self) -> Result<bool, Refusal> {
        Ok(self.info()[5] != 0)
    }
    fn space(&self) -> Result<Space, Refusal> {
        let a = self.info();
        Ok(Space {
            disk: a[1],
            reclaimable: a[2],
            allowance: (a[4] != 0).then_some(a[3]),
        })
    }
}
