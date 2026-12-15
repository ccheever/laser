//! The producer reserves world occupancy before publication. Focus loss and unmount
//! have reserved mailbox slots. Window ends have their own crossing.
use crate::{ffi::*, lock};
use crate::{windows::Windows, NoticeWake, WindowId, WindowWait};
use exact_game_host::{HostTime, Level, Refusal, ViewFacts, WallTime};
use std::sync::{Arc, Mutex};
#[derive(Debug)]
pub enum Posted<E> {
    Device {
        at: HostTime,
        event: E,
    },
    Focus {
        at: HostTime,
        wall: WallTime,
        focused: bool,
    },
    Post {
        at: HostTime,
        text: Box<str>,
    },
}
impl<E> Posted<E> {
    pub(crate) fn charge(&self) -> (HostTime, usize) {
        match self {
            Self::Device { at, .. } | Self::Focus { at, .. } => (*at, 0),
            Self::Post { at, text } => (*at, text.len()),
        }
    }
}

/// Typed reason a [`Handle`] refused to enqueue an input or window (LLP 1225.004 D1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnsentKind {
    /// Bounded queue or byte budget is temporarily full; retry after a tick.
    Capacity,
    /// Mount is not yet ready to accept input; retry once ready.
    NotReady,
    /// Mount has ended or disconnected; stop retrying.
    Closed,
    /// Caller supplied an invalid argument (e.g. invalid view facts or window id).
    Invalid,
}

/// A contact reserves its terminal transition when its opening sample is accepted.
#[cfg(exact_game_two_contacts)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ContactEdge {
    Begin,
    Sample,
    End,
}

/// The caller still owns a value whose post was refused.
#[derive(Debug)]
pub struct Unsent<T> {
    pub value: T,
    pub why: Refusal,
    pub kind: UnsentKind,
}

type SizeSlot = Arc<Mutex<Option<ViewFacts>>>;
pub(crate) enum Notice<E> {
    Input(Posted<E>),
    Size(WindowId, SizeSlot),
    Visibility(bool, WallTime),
    Active(bool, WallTime),
    Pressure(Level, Level),
    Detach(WallTime, bool),
}

struct Mail<E> {
    q: [u64; 13],
    slots: Box<[Option<Notice<E>>]>,
}
impl<E> Mail<E> {
    fn op(&mut self, op: u32, a: u64, b: u64) -> u32 {
        gm_channel(&mut self.q, op, a, b).unwrap()
    }
}
pub(crate) struct Shared<E> {
    pub records: crate::record::Records,
    pub wake: NoticeWake,
    mail: Mutex<Mail<E>>,
}
impl<E> Shared<E> {
    pub fn op(&self, op: u32, a: u64, b: u64) -> u32 {
        lock(&self.mail).op(op, a, b)
    }
    pub fn read(&self, i: usize) -> u64 {
        lock(&self.mail).q[i]
    }
}
pub struct Handle<E, W> {
    shared: Arc<Shared<E>>,
    windows: Arc<Mutex<Windows<W>>>,
    size: Option<(WindowId, SizeSlot)>,
    front: usize,
}
pub struct Notices<E, W> {
    pub(crate) shared: Arc<Shared<E>>,
    pub(crate) windows: Arc<Mutex<Windows<W>>>,
}
pub fn channel<E, W>() -> (Handle<E, W>, Notices<E, W>) {
    endpoints(NoticeWake::default())
}
pub fn channel_with_wake<E, W>(
    interrupt: impl Fn() + Send + Sync + 'static,
) -> (Handle<E, W>, Notices<E, W>) {
    endpoints(NoticeWake::with_signal(interrupt))
}
fn endpoints<E, W>(wake: NoticeWake) -> (Handle<E, W>, Notices<E, W>) {
    let shared = Arc::new(Shared {
        records: Default::default(),
        wake,
        mail: Mutex::new(Mail {
            q: [0; 13],
            slots: (0..130).map(|_| None).collect(),
        }),
    });
    let windows = Arc::new(Mutex::new(Windows::default()));
    (
        Handle {
            shared: shared.clone(),
            windows: windows.clone(),
            size: None,
            front: 1,
        },
        Notices { shared, windows },
    )
}
impl<E, W> Notices<E, W> {
    pub fn wake(&self) -> NoticeWake {
        self.shared.wake.arm()
    }
    pub(crate) fn recv(&self) -> Result<Notice<E>, u32> {
        let mut m = lock(&self.shared.mail);
        let result = m.op(3, 0, 0);
        let i = m.q[10] as usize;
        if result != 0 {
            return Err(result);
        }
        Ok(m.slots[i].take().unwrap())
    }
    pub(crate) fn retire(&self) {
        let mut m = lock(&self.shared.mail);
        m.op(5, 0, 0);
        let slots = std::mem::take(&mut m.slots);
        drop(m);
        drop(slots);
    }
}
impl<E, W> Drop for Notices<E, W> {
    fn drop(&mut self) {
        self.shared.op(1, 0, 0);
        lock(&self.windows).seal(WallTime(0));
        loop {
            let end = lock(&self.windows).take_end();
            let Some((id, _, _, w)) = end else { break };
            lock(&self.windows).complete(id);
            drop(w);
        }
        self.retire();
    }
}
impl<E, W> Drop for Handle<E, W> {
    fn drop(&mut self) {
        self.shared.op(4, 0, 0);
        self.shared.wake.signal();
    }
}
fn refusal<T>(value: T, code: u32) -> Unsent<T> {
    use UnsentKind::*;
    let (kind, reason) = match code {
        1 => (Closed, "mount ended; open another mount"),
        2 => (NotReady, "wait for a ready mount before posting input"),
        3 => (Capacity, "input queue full; retry after a tick"),
        4 => (Capacity, "post bytes full; shorten or retry after a tick"),
        5 => (
            Capacity,
            "notice queue full; retry after the frame thread takes notices",
        ),
        6 => (
            Invalid,
            "send a contact in slot 0 or 1 while the world is visible, active and focused",
        ),
        7 => (Invalid, "a held input starts once and ends in its own slot"),
        _ => unreachable!(),
    };
    Unsent {
        value,
        why: Refusal(reason.into()),
        kind,
    }
}
fn valid(f: ViewFacts) -> Result<(), Refusal> {
    let v = GhView {
        x: f.points[0],
        y: f.points[1],
        scale: f.scale,
        top: f.safe[0],
        right: f.safe[1],
        bottom: f.safe[2],
        left: f.safe[3],
    };
    if gh_pixels(&v).unwrap().width == 0 {
        return Err(Refusal("supply finite positive view extents and scale, 1 to 8192 pixels per side and nonnegative insets".into()));
    }
    Ok(())
}
impl<E, W> Handle<E, W> {
    pub fn take_record(&mut self) -> Option<crate::Snapshot> {
        self.shared.records.take(&mut self.front)
    }
    fn send(&self, n: Notice<E>, op: u32, a: u64, b: u64) -> Result<(), Unsent<Notice<E>>> {
        let mut m = lock(&self.shared.mail);
        match m.op(op, a, b) {
            0 => {
                let i = m.q[10] as usize;
                m.slots[i] = Some(n);
                drop(m);
                self.shared.wake.signal();
                Ok(())
            }
            8 => {
                drop(m);
                Ok(())
            }
            code => {
                drop(m);
                Err(refusal(n, code))
            }
        }
    }
    fn post(&self, v: Posted<E>, op: u32, a: u64) -> Result<(), Unsent<Posted<E>>> {
        let b = v.charge().1 as u64;
        self.send(Notice::Input(v), op, a, b).map_err(|e| {
            let Notice::Input(value) = e.value else {
                unreachable!()
            };
            Unsent {
                value,
                why: e.why,
                kind: e.kind,
            }
        })
    }
    #[cfg(exact_game_two_contacts)]
    pub fn contact_input(
        &mut self,
        at: HostTime,
        event: E,
        slot: u8,
        edge: ContactEdge,
    ) -> Result<(), Unsent<Posted<E>>> {
        self.post(Posted::Device { at, event }, 14 + edge as u32, slot as u64)
    }
    pub fn input(&mut self, v: Posted<E>) -> Result<(), Unsent<Posted<E>>> {
        let op = match &v {
            Posted::Focus { focused: true, .. } => 7,
            Posted::Focus { focused: false, .. } => 8,
            _ => 6,
        };
        self.post(v, op, 0)
    }
    pub fn focus(&mut self, at: HostTime, wall: WallTime, focused: bool) -> Result<(), Refusal> {
        self.input(Posted::Focus { at, wall, focused })
            .map_err(|e| e.why)
    }
    pub fn size(&mut self, id: WindowId, f: ViewFacts) -> Result<(), Refusal> {
        valid(f)?;
        if let Some((owner, slot)) = &self.size {
            if let Ok(mut v) = slot.try_lock() {
                if gm_replace(owner.0, id.0, v.is_some()).unwrap() {
                    *v = Some(f);
                    return Ok(());
                }
            }
        }
        let slot = Arc::new(Mutex::new(Some(f)));
        self.send(Notice::Size(id, slot.clone()), 9, 0, 0)
            .map_err(|e| e.why)?;
        self.size = Some((id, slot));
        Ok(())
    }
    pub fn visible(&mut self, shown: bool, at: WallTime) -> Result<(), Refusal> {
        self.send(Notice::Visibility(shown, at), 10, shown as u64, 0)
            .map_err(|e| e.why)
    }
    pub fn stop(&mut self, at: WallTime) -> Result<(), Refusal> {
        self.send(Notice::Active(false, at), 11, 0, 0)
            .map_err(|e| e.why)
    }
    pub fn start(&mut self, at: WallTime) -> Result<(), Refusal> {
        self.send(Notice::Active(true, at), 11, 1, 0)
            .map_err(|e| e.why)
    }
    pub fn pressure(&mut self, m: Level, t: Level) -> Result<(), Refusal> {
        self.send(Notice::Pressure(m, t), 12, 0, 0)
            .map_err(|e| e.why)
    }
    pub fn unmount(&mut self, at: WallTime, save: bool) -> Result<(), Refusal> {
        self.send(Notice::Detach(at, save), 13, 0, 0)
            .map_err(|e| e.why)
    }
    pub fn window(
        &mut self,
        id: WindowId,
        value: W,
        f: ViewFacts,
        at: WallTime,
    ) -> Result<(), Unsent<W>> {
        let stage = self.shared.read(0);
        let validation = valid(f);
        match gm_offer(stage, validation.is_ok()).unwrap() {
            1 => {
                return Err(Unsent {
                    value,
                    kind: UnsentKind::Closed,
                    why: Refusal("open another mount before posting a window".into()),
                });
            }
            2 => {
                let why = validation.unwrap_err();
                return Err(Unsent {
                    value,
                    why,
                    kind: UnsentKind::Invalid,
                });
            }
            0 => {}
            _ => unreachable!(),
        }
        lock(&self.windows).offer(id, value, f, at, self.shared.read(4))?;
        self.shared.wake.signal();
        Ok(())
    }
    pub fn end_window(&self, id: WindowId, at: WallTime) -> Result<WindowWait, Refusal> {
        let w = lock(&self.windows).request(id, at, self.shared.read(4))?;
        self.shared.wake.signal();
        Ok(w)
    }
}
