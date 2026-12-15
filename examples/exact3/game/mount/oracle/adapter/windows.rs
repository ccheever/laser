use crate::{ffi::*, lock, Refusal, Unsent, UnsentKind, ViewFacts, WallTime};
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::time::Duration;
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct WindowId(pub u64);
impl WindowId {
    pub const INITIAL: Self = Self(1);
}
#[derive(Debug, PartialEq, Eq)]
pub enum WindowEnd {
    Completed,
    TimedOut { first: bool },
}
pub struct WindowWait {
    pub id: WindowId,
    completion: Arc<Completion>,
}
type EndState = [u64; 2];
#[derive(Default)]
struct Completion {
    state: Mutex<EndState>,
    changed: Condvar,
}
impl Completion {
    fn finish(&self) -> bool {
        let missed = gm_completion(&mut *lock(&self.state), true).unwrap();
        self.changed.notify_all();
        missed != 0
    }
}
impl WindowWait {
    pub fn wait(&self, bound: Duration) -> WindowEnd {
        self.wait_with(bound, |cv, state, d| {
            cv.wait_timeout_while(state, d, |s| s[0] == 0)
                .unwrap_or_else(|e| e.into_inner())
                .0
        })
    }
    fn wait_with<'a>(
        &'a self,
        bound: Duration,
        wait: impl FnOnce(&Condvar, MutexGuard<'a, EndState>, Duration) -> MutexGuard<'a, EndState>,
    ) -> WindowEnd {
        let c = &self.completion;
        let n = gm_bound(crate::forecast::nanos(bound, false, false).unwrap()).unwrap();
        let mut s = wait(&c.changed, lock(&c.state), Duration::from_nanos(n));
        match gm_completion(&mut *s, false).unwrap() {
            0 => WindowEnd::Completed,
            x => WindowEnd::TimedOut { first: x == 1 },
        }
    }
}
struct Slot<W> {
    value: Option<(W, ViewFacts)>,
    end: Arc<Completion>,
}
impl<W> Default for Slot<W> {
    fn default() -> Self {
        Self {
            value: None,
            end: Arc::default(),
        }
    }
}
pub(crate) struct Windows<W> {
    state: [u64; 776],
    slots: Box<[Option<Slot<W>>]>,
}
impl<W> Default for Windows<W> {
    fn default() -> Self {
        let mut w = Self {
            state: [0; 776],
            slots: (0..128).map(|_| None).collect(),
        };
        w.call(0, 0, 0, 0);
        w.slots[0] = Some(Slot::default());
        w
    }
}
impl<W> Windows<W> {
    fn call(&mut self, op: u32, id: u64, at: u64, f: u64) -> u32 {
        gm_windows(&mut self.state, op, id, at, f).unwrap()
    }
    fn slot(&mut self) -> &mut Slot<W> {
        self.slots[self.state[4] as usize].as_mut().unwrap()
    }
    pub fn launch(&mut self, w: W, f: ViewFacts, t: WallTime) {
        self.call(1, 0, t.0, 0);
        self.slot().value = Some((w, f));
    }
    pub fn offer(
        &mut self,
        id: WindowId,
        value: W,
        f: ViewFacts,
        t: WallTime,
        after: u64,
    ) -> Result<(), Unsent<W>> {
        let (kind, msg) = match self.call(2, id.0, t.0, after) {
            1 => (
                UnsentKind::Closed,
                "open another mount before posting a window",
            ),
            2 => (UnsentKind::Invalid, "use the next window identity"),
            3 => (
                UnsentKind::Capacity,
                "retry the window after outstanding windows are released",
            ),
            6 => {
                self.slots[self.state[4] as usize] = Some(Slot {
                    value: Some((value, f)),
                    end: Arc::default(),
                });
                return Ok(());
            }
            _ => unreachable!(),
        };
        Err(Unsent {
            value,
            kind,
            why: Refusal(msg.into()),
        })
    }
    pub fn request(
        &mut self,
        id: WindowId,
        t: WallTime,
        after: u64,
    ) -> Result<WindowWait, Refusal> {
        let completion = match self.call(3, id.0, t.0, after) {
            2 => return Err(Refusal("name a window posted to this mount".into())),
            4 => {
                let c = Arc::new(Completion::default());
                c.finish();
                c
            }
            6 => self.slot().end.clone(),
            _ => unreachable!(),
        };
        Ok(WindowWait { id, completion })
    }
    pub fn pending(&mut self) -> bool {
        self.call(4, 0, 0, 0) == 5
    }
    pub fn take_end(&mut self) -> Option<(WindowId, WallTime, u64, Option<W>)> {
        (self.call(5, 0, 0, 0) == 6).then(|| {
            (
                WindowId(self.state[5]),
                WallTime(self.state[6]),
                self.state[7],
                self.slot().value.take().map(|v| v.0),
            )
        })
    }
    pub fn take_arrival(&mut self, through: u64) -> Option<(WindowId, W, ViewFacts, WallTime)> {
        (self.call(6, 0, 0, through) == 6).then(|| {
            let (w, f) = self.slot().value.take().unwrap();
            (WindowId(self.state[5]), w, f, WallTime(self.state[6]))
        })
    }
    pub fn complete(&mut self, id: WindowId) -> bool {
        assert_eq!(self.call(7, id.0, 0, 0), 6);
        self.slots[self.state[4] as usize]
            .take()
            .unwrap()
            .end
            .finish()
    }
    pub fn seal(&mut self, at: WallTime) {
        self.call(8, 0, at.0, 0);
    }
}
