use crate::{
    debt::{share, Debt},
    files::{emit, pool_files, WorkerFiles},
    packet::{invalid, Packet},
    pool::Pool,
};
use exact_store_api::{Durability, Refusal, Store, Value};
use exact_store_web::{Options, WebDirectory, WebStore, WorkerGrant};
use kbridge::ffi as k;
use std::num::NonZeroU64;

type Files = Pool<WorkerFiles>;
type Directory = WebDirectory<Files, WorkerGrant>;
pub struct Session {
    s: [u64; 5],
    fields: [u64; 3],
    pool: Files,
    dir: Directory,
    store: Option<WebStore<Files, ()>>,
    debt: Debt,
    options: Options,
    input: Vec<u8>,
    answers: Vec<Option<Value>>,
    reason: String,
    preparation: String,
}

fn encode(e: Refusal, text: &mut String) -> (u32, u64, u64) {
    use Refusal::*;
    match e {
        KeyOutOfBounds { bytes } => (1, bytes as u64, 0),
        ReservedKey => (2, 0, 0),
        BatchOutOfBounds => (3, 0, 0),
        Superseded {
            requested,
            recorded,
        } => (4, requested, recorded),
        Busy => (5, 0, 0),
        Full => (6, 0, 0),
        HostFailure(s) => {
            *text = s;
            (7, text.as_ptr() as u64, text.len() as u64)
        }
        NotAByteStore => (8, 0, 0),
        UnsupportedFormat { version } => (9, version as u64, 0),
        CannotRecover(s) => {
            *text = s;
            (10, text.as_ptr() as u64, text.len() as u64)
        }
    }
}
fn prepare(s: &mut [u64], text: &mut String, result: Result<bool, Refusal>) {
    let (tag, a, b) = match result {
        Ok(more) => (0, more as u64, 0),
        Err(e) => encode(e, text),
    };
    k::wh_prepared(s, tag, a, b).unwrap();
}
impl Session {
    fn drive(&mut self, op: u32, arg: u64, opts: Option<Options>) -> u32 {
        let mut j = [0; 6];
        let mut keys: Option<Vec<&[u8]>> = None;
        let mut bounds = None;
        let mut batch = None;
        let mut answer = None;
        let mut answers = None;
        let mut owed = false;
        loop {
            let cmd = k::wh_session(&mut self.s, &mut j, op, arg).unwrap();
            let effect: Result<(), Refusal> = (|| {
                match cmd {
                    0 => {}
                    1 => {
                        let options = opts.unwrap();
                        self.dir = Directory::with_granted_options(self.pool.clone(), options)?;
                        self.options = options;
                    }
                    2 => match self.pool.open(&self.dir, pool_files(), arg, 0) {
                        Ok((store, served, new)) => {
                            self.store = Some(store);
                            prepare(&mut self.s, &mut self.preparation, served);
                            j[2] = new as u64;
                        }
                        Err(e) => {
                            j[4] = e.during_repair as u64;
                            return Err(e.refusal);
                        }
                    },
                    3 => answer = self.store.as_ref().unwrap().get(&self.input)?,
                    4 => {
                        answers = Some(
                            self.store
                                .as_ref()
                                .unwrap()
                                .get_many(&keys.take().unwrap_or_default())?,
                        )
                    }
                    5 => {
                        let handle = self.store.as_ref().unwrap();
                        owed = handle.written().owes;
                        handle.range(bounds.take().unwrap(), &mut |key, v| emit(key, Some(v)))?
                    }
                    6 => {
                        let durability = [Durability::Relaxed, Durability::Strict][j[5] as usize];
                        self.store
                            .as_mut()
                            .unwrap()
                            .commit(batch.as_ref().unwrap(), durability)?
                    }
                    7 => j[2] = self.store.as_mut().unwrap().maintain()? as u64,
                    8 => {
                        let space = self.store.as_ref().unwrap().space()?;
                        j[2] = space.disk;
                        j[3] = space.reclaimable;
                        j[4] = space.allowance.unwrap_or(u64::MAX)
                    }
                    9 => j[2] = self.store.as_ref().unwrap().backpressure_count(),
                    10 => drop(self.store.take()),
                    11 => prepare(
                        &mut self.s,
                        &mut self.preparation,
                        self.pool.destroy(&self.dir, pool_files())?,
                    ),
                    14 => keys = Some(Packet::new(&self.input).keys()?),
                    15 => bounds = Some(Packet::new(&self.input).range(j[5] != 0)?),
                    16 => batch = Some(Packet::new(&self.input).batch()?),
                    20 => {
                        self.debt = Debt::default();
                        self.debt
                            .open(self.store.as_ref().unwrap().written(), self.pool.held())
                    }
                    21 => {
                        emit(&[], answer.as_deref());
                    }
                    22 => unreachable!(),
                    23 => self.debt.read(owed, self.store.as_ref().unwrap().written()),
                    24 => self.debt.charge(
                        self.store.as_ref().unwrap().written(),
                        self.pool.held(),
                        self.input.len(),
                    ),
                    25 => self.debt.refuse(
                        self.store.as_ref().unwrap().written(),
                        self.pool.held(),
                        share(batch.as_ref().unwrap(), &self.options),
                    ),
                    26 | 27 => {
                        let check: fn(&mut WebStore<Files, ()>) -> Result<(), Refusal> = match cmd {
                            26 => |_: &mut WebStore<Files, ()>| Ok(()),
                            _ => WebStore::claim,
                        };
                        let result = self
                            .pool
                            .serve(true, self.store.as_mut().unwrap(), 1, check);
                        prepare(&mut self.s, &mut self.preparation, result)
                    }
                    28 => {
                        let step = match self.s[1] {
                            0 => None,
                            5 => Some(Refusal::Busy),
                            _ => Some(Refusal::Full),
                        };
                        self.debt.pay(
                            self.store.as_ref().unwrap().written(),
                            (j[1] == 0).then_some(j[2] != 0),
                            step.as_ref(),
                        );
                    }
                    40 => return Err(invalid()),
                    41 => return Err(Refusal::HostFailure("open the byte store first".into())),
                    _ => unreachable!(),
                }
                Ok(())
            })();
            if let Err(e) = effect {
                let (tag, a, b) = encode(e, &mut self.reason);
                j[1] = tag.into();
                j[2] = a;
                j[3] = b;
            }
            if cmd == 0 || cmd == 40 || cmd == 41 {
                break;
            }
            if cmd == 4 && j[1] == 0 {
                let next = k::wh_session(&mut self.s, &mut j, op, arg).unwrap();
                assert_eq!(next, 22);
                drop(keys);
                drop(bounds);
                let values = answers.unwrap();
                self.input.clear();
                let n = k::wh_answer_bytes(values.len() as u32).unwrap() as usize;
                if self.input.try_reserve_exact(n).is_err() {
                    j[1] = 6;
                    break;
                }
                self.input.resize(n, 0);
                for (i, v) in values.iter().enumerate() {
                    let (ptr, len) = v
                        .as_deref()
                        .map_or((0, 0), |x| (x.as_ptr() as u32, x.len() as u32));
                    k::wh_answer(&mut self.input, i as u32, ptr, len, v.is_some()).unwrap();
                }
                j[2] = self.input.as_ptr() as u64;
                j[3] = values.len() as u64;
                self.answers = values;
                break;
            }
        }
        k::wh_report(&mut self.fields, j[1] as u32, j[2], j[3], j[4]).unwrap()
    }
}
#[no_mangle]
pub extern "C" fn session_new() -> Box<Session> {
    let pool = Pool::new(WorkerFiles, k::wh_config(3).unwrap() as usize);
    Box::new(Session {
        s: [0; 5],
        fields: [0; 3],
        dir: Directory::with_file_grant(pool.clone()),
        pool,
        store: None,
        debt: Debt::default(),
        options: Options::default(),
        input: Vec::new(),
        answers: Vec::new(),
        reason: String::new(),
        preparation: String::new(),
    })
}
#[no_mangle]
pub extern "C" fn session_drop(_: Box<Session>) {}
#[no_mangle]
pub extern "C" fn input(s: &mut Session, n: usize) -> *mut u8 {
    s.answers.clear();
    s.input.clear();
    if !k::wh_input(n as u32).unwrap() || s.input.try_reserve_exact(n).is_err() {
        return std::ptr::null_mut();
    }
    s.input.resize(n, 0);
    s.input.as_mut_ptr()
}
#[no_mangle]
pub extern "C" fn details(s: &Session) -> *const u64 {
    s.fields.as_ptr()
}
#[no_mangle]
pub extern "C" fn options(
    s: &mut Session,
    slice_bytes: usize,
    freeze_bytes: u64,
    ratio: u64,
    backpressure_bytes: u64,
) -> u32 {
    s.drive(
        1,
        ratio,
        NonZeroU64::new(ratio).map(|level_ratio| Options {
            slice_bytes,
            freeze_bytes,
            level_ratio,
            backpressure_bytes,
            ..Options::default()
        }),
    )
}
#[no_mangle]
pub extern "C" fn pool() -> usize {
    k::wh_config(2).unwrap() as usize
}
#[no_mangle]
pub extern "C" fn debt(s: &Session, n: usize) -> u32 {
    if k::wh_live(&s.s).unwrap() {
        s.debt.state(n)
    } else {
        0
    }
}
#[cfg(debug_assertions)]
#[no_mangle]
pub extern "C" fn rate(n: u64) -> u64 {
    crate::debt::rate(n)
}
#[no_mangle]
pub extern "C" fn open(s: &mut Session, x: u64) -> u32 {
    s.drive(2, x as u64, None)
}
#[no_mangle]
pub extern "C" fn get(s: &mut Session) -> u32 {
    s.drive(3, 0, None)
}
#[no_mangle]
pub extern "C" fn get_many(s: &mut Session) -> u32 {
    s.drive(4, 0, None)
}
#[no_mangle]
pub extern "C" fn range(s: &mut Session, x: u32) -> u32 {
    s.drive(5, x as u64, None)
}
#[no_mangle]
pub extern "C" fn commit(s: &mut Session, x: u32) -> u32 {
    s.drive(6, x as u64, None)
}
#[no_mangle]
pub extern "C" fn maintain(s: &mut Session) -> u32 {
    s.drive(7, 0, None)
}
#[no_mangle]
pub extern "C" fn space(s: &mut Session) -> u32 {
    s.drive(8, 0, None)
}
#[no_mangle]
pub extern "C" fn backpressure_count(s: &mut Session) -> u32 {
    s.drive(9, 0, None)
}
#[no_mangle]
pub extern "C" fn close(s: &mut Session) -> u32 {
    s.drive(10, 0, None)
}
#[no_mangle]
pub extern "C" fn destroy(s: &mut Session) -> u32 {
    s.drive(11, 0, None)
}
#[no_mangle]
pub extern "C" fn served(s: &mut Session) -> u32 {
    s.drive(12, 0, None)
}
