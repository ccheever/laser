use super::{gc, FrozenSnapshot, Tick};
use exact_game_durable::{Refusal, Store};
use std::sync::{Arc, Condvar, Mutex};
type Transform = Box<dyn FnOnce(Option<Vec<u8>>) -> Result<Option<Vec<u8>>, Refusal> + Send>;
enum Loan {
    Keep(FrozenSnapshot),
    Raw(Vec<u8>),
    Update(Option<Tick>, Transform),
    Drop,
}
struct Loans {
    q: Vec<u64>,
    pins: Vec<Option<(String, Loan)>>,
}
type Shared = Arc<(Mutex<Loans>, Condvar)>;
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SaverStatus {
    pub last_committed_tick: Option<Tick>,
    pub pending: usize,
    pub last_error: Option<Refusal>,
}
pub struct BackgroundSaver {
    shared: Shared,
    worker: Option<std::thread::JoinHandle<()>>,
}
fn error(r: gc::GcSaverStatus) -> Option<Refusal> {
    match r.error {
        0 => None,
        1 => Some(Refusal::Name),
        2 => Some(Refusal::Unavailable),
        3 => Some(Refusal::Quota {
            size: usize::try_from(r.detail).unwrap(),
        }),
        4 => Some(Refusal::Fault),
        _ => unreachable!(),
    }
}
fn perform(s: &mut impl Store, mut request: u32, name: &str, loan: Loan) -> (u32, u64) {
    let mut loan = Some(loan);
    let mut bytes = None;
    loop {
        let result = match request {
            1 => {
                let Loan::Keep(snapshot) = loan.take().unwrap() else {
                    unreachable!()
                };
                match snapshot.to_save_bytes() {
                    Ok(b) => {
                        bytes = Some(b);
                        Ok(())
                    }
                    Err(_) => Err(None),
                }
            }
            2 => {
                let payload = match &loan {
                    Some(Loan::Raw(b)) => b,
                    _ => bytes.as_ref().unwrap(),
                };
                s.put(name, payload).map_err(Some)
            }
            3 => s.get(name).map(|b| bytes = b).map_err(Some),
            4 => s.drop(name).map_err(Some),
            5 => {
                let Loan::Update(_, f) = loan.take().unwrap() else {
                    unreachable!()
                };
                f(bytes.take()).map(|b| bytes = b).map_err(Some)
            }
            _ => unreachable!(),
        };
        let (code, detail) = match result {
            Ok(()) => (0, 0),
            Err(Some(Refusal::Name)) => (1, 0),
            Err(Some(Refusal::Unavailable)) => (2, 0),
            Err(Some(Refusal::Quota { size })) => (3, size as u64),
            Err(Some(Refusal::Fault)) => (4, 0),
            Err(None) => (5, 0),
        };
        let next = gc::gc_archives_effect(request, code, detail, bytes.is_some()).unwrap();
        if next.request == 0 {
            return (next.error, next.detail);
        }
        request = next.request;
    }
}
fn worker(shared: Shared, mut store: impl Store) {
    let (lock, cv) = &*shared;
    loop {
        let mut l = lock.lock().unwrap();
        let job = loop {
            let j = gc::gc_archives_next(&mut l.q).unwrap();
            match j.request {
                0 => l = cv.wait(l).unwrap(),
                5 => return,
                _ => break j,
            }
        };
        let (name, loan) = l.pins[job.slot as usize].take().unwrap();
        drop(l);
        let (code, detail) = perform(&mut store, job.request, &name, loan);
        let mut l = lock.lock().unwrap();
        assert!(gc::gc_archives_finish(&mut l.q, job.slot, code, detail).unwrap());
        cv.notify_all()
    }
}
impl BackgroundSaver {
    pub fn spawn<S: Store + Send + 'static>(store: S) -> Self {
        let mut q = vec![0; 32];
        assert_eq!(gc::gc_background_saver_spawn(&mut q).unwrap(), 0);
        let shared = Arc::new((
            Mutex::new(Loans {
                q,
                pins: Vec::new(),
            }),
            Condvar::new(),
        ));
        let bg = shared.clone();
        let worker = Some(std::thread::spawn(move || worker(bg, store)));
        Self { shared, worker }
    }
    fn send(&self, name: String, loan: Loan) {
        let (lock, cv) = &*self.shared;
        let mut state = lock.lock().unwrap();
        let Loans { q, pins } = &mut *state;
        let slot = loop {
            let tail = gc::gc_archives_tail_slot(q).unwrap() as usize;
            let prior = pins
                .get(tail)
                .and_then(Option::as_ref)
                .map_or("", |x| x.0.as_str());
            let i = match &loan {
                Loan::Keep(snap) => gc::gc_background_saver_submit_keep(
                    q,
                    name.as_bytes(),
                    prior.as_bytes(),
                    snap.tick().0,
                ),
                Loan::Raw(_) => gc::gc_background_saver_submit_put_raw(q),
                Loan::Update(t, _) => {
                    gc::gc_background_saver_submit_update(q, t.is_some(), t.unwrap_or(Tick(0)).0)
                }
                Loan::Drop => gc::gc_background_saver_submit_drop(q),
            }
            .unwrap();
            if i != 0 {
                break i as usize;
            }
            q.resize(q.len() * 2, 0);
        };
        if slot >= pins.len() {
            pins.resize_with(slot + 1, || None);
        }
        pins[slot] = Some((name, loan));
        cv.notify_one()
    }
    pub fn submit_keep(&self, name: impl Into<String>, snap: FrozenSnapshot) {
        self.send(name.into(), Loan::Keep(snap))
    }
    pub fn submit_put_raw(&self, name: impl Into<String>, bytes: Vec<u8>) {
        self.send(name.into(), Loan::Raw(bytes))
    }
    pub fn submit_update(
        &self,
        name: impl Into<String>,
        tick: Option<Tick>,
        f: impl FnOnce(Option<Vec<u8>>) -> Result<Option<Vec<u8>>, Refusal> + Send + 'static,
    ) {
        self.send(name.into(), Loan::Update(tick, Box::new(f)))
    }
    pub fn submit_drop(&self, name: impl Into<String>) {
        self.send(name.into(), Loan::Drop)
    }
    pub fn poll_status(&self) -> SaverStatus {
        let state = self.shared.0.lock().unwrap();
        let r = gc::gc_background_saver_poll_status(&state.q).unwrap();
        SaverStatus {
            last_committed_tick: (r.has_tick != 0).then_some(Tick(r.tick)),
            pending: r.pending as usize,
            last_error: error(r),
        }
    }
    pub fn flush(&self) -> Result<(), Refusal> {
        let (lock, cv) = &*self.shared;
        let mut l = lock.lock().unwrap();
        loop {
            let r = gc::gc_background_saver_flush(&mut l.q).unwrap();
            if r.pending == 0 {
                return error(r).map_or(Ok(()), Err);
            }
            l = cv.wait(l).unwrap()
        }
    }
}
impl Drop for BackgroundSaver {
    fn drop(&mut self) {
        let (lock, cv) = &*self.shared;
        gc::gc_archives_shutdown(&mut lock.lock().unwrap().q).unwrap();
        cv.notify_all();
        if let Some(w) = self.worker.take() {
            let _ = w.join();
        }
    }
}
