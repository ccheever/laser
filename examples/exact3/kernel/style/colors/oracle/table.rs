use super::WideValue;
use crate::style::ColorValue;
use laser_style as k;
use std::sync::{
    atomic::{AtomicU64, Ordering},
    Arc, LazyLock, Mutex, MutexGuard,
};

pub const GRACE: u64 = 1024;
pub const SPAN: u64 = 3072;
const WIDE_CAP: usize = super::WIDE_CAP;
pub(in crate::style) struct Table {
    state: [u64; 14],
    pub(super) slots: Vec<u64>,
    holds: Vec<u64>,
    heads: Vec<u32>,
    removed: Vec<u32>,
    bytes: Vec<u8>,
    pub(super) live: Vec<k::KsWideSlot>,
    pub(super) handles: Vec<Option<Arc<WideValue>>>,
}
static TABLE: LazyLock<Mutex<Table>> = LazyLock::new(|| {
    Mutex::new(Table {
        state: {
            let mut state = [0; 14];
            state[13] = u64::from(option_env!("KS_OVERFLOW_CHECKS") == Some("yes"));
            state
        },
        slots: Vec::new(),
        holds: Vec::new(),
        heads: vec![0; WIDE_CAP],
        removed: vec![0; WIDE_CAP],
        bytes: Vec::new(),
        live: Vec::new(),
        handles: Vec::new(),
    })
});
pub(in crate::style) fn table() -> Result<MutexGuard<'static, Table>, ()> {
    TABLE.lock().map_err(|_| ())
}
struct ThreadGone(u64);
static NEXT: AtomicU64 = AtomicU64::new(1);
thread_local! {
    static THREAD: ThreadGone = ThreadGone(NEXT.fetch_add(1,Ordering::Relaxed));
}
pub(in crate::style) fn thread() -> u64 {
    THREAD.try_with(|t| t.0).unwrap_or(0)
}
impl Drop for ThreadGone {
    fn drop(&mut self) {
        if let Ok(mut t) = table() {
            t.hold(7, 0, self.0, &[]);
        }
    }
}
impl Table {
    pub(in crate::style) fn get(&self, id: u16) -> Option<Arc<WideValue>> {
        let handle = k::ks_wide_reference(id.into(), &self.live).unwrap();
        self.handles[handle.checked_sub(1)? as usize].clone()
    }
    fn hold(&mut self, event: u32, id: u64, thread: u64, mark: &[u64]) -> u64 {
        let room = k::ks_wide_room(event, 0, &self.state).unwrap();
        let Ok(words) = u32::try_from(room.holds) else {
            return u64::MAX;
        };
        self.holds.resize(words as usize, 0);
        k::ks_wide_hold(event, id, thread, mark, &mut self.state, &mut self.holds).unwrap()
    }
    pub(in crate::style) fn intern(&mut self, text: &str, v: &[u64]) -> Option<u16> {
        let room = k::ks_wide_room(8, u32::try_from(text.len()).ok()?, &self.state).unwrap();
        self.bytes
            .resize(room.bytes.min(u32::MAX.into()) as usize, 0);
        self.slots.resize(room.words as usize, 0);
        self.live.resize(
            room.rows as usize,
            k::KsWideSlot {
                value: u32::MAX,
                ..Default::default()
            },
        );
        self.handles.resize(room.rows as usize, None);
        let change = k::ks_wide_publish(
            text.as_bytes(),
            v,
            thread(),
            &mut self.state,
            &mut self.slots,
            &mut self.holds,
            &mut self.heads,
            &mut self.removed,
            &mut self.bytes,
            &mut self.live,
        )
        .unwrap();
        for &i in &self.removed[..change.release as usize] {
            self.handles[i as usize] = None;
        }
        if change.install != 0 {
            self.handles[change.install as usize - 1] = Some(Arc::new(WideValue {
                light: super::unpack(&v[1..]),
                dark: (v[0] & 1 != 0).then(|| super::unpack(&v[6..])),
                text: text.into(),
                modern: [v[0] & 2 != 0, v[0] & 4 != 0],
            }));
        }
        if change.id == -1 {
            crate::diagnostic(format_args!("{}", message(1, 0, &[], text)));
        }
        u16::try_from(change.id).ok()
    }
}
fn message(kind: u32, id: u16, mark: &[u64], text: &str) -> String {
    let mut dst = vec![0; text.len() + 160];
    let n = k::ks_wide_message(kind, id.into(), mark, text.as_bytes(), &mut dst).unwrap();
    assert!(n > 0 && n <= dst.len() as u64);
    dst.truncate(usize::try_from(n).unwrap());
    String::from_utf8(dst).unwrap()
}
impl std::fmt::Debug for WideMark {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&message(0, 0, &self.0, ""))
    }
}
fn status(query: u32) -> u64 {
    table().map_or(0, |t| k::ks_wide_status(query, &t.state).unwrap())
}
pub fn used() -> usize {
    status(0) as usize
}
pub fn refusals() -> u64 {
    status(1)
}

#[derive(Debug)]
pub struct Holder {
    id: u64,
    #[allow(dead_code)]
    thread: Option<std::thread::ThreadId>,
}
impl Default for Holder {
    fn default() -> Self {
        Self::new()
    }
}
impl Holder {
    pub fn new() -> Self {
        let id = table().map_or(u64::MAX, |mut t| t.hold(0, 0, thread(), &[]));
        Self {
            id,
            thread: Some(std::thread::current().id()),
        }
    }
    pub fn publish(&self, mark: WideMark) {
        if let Ok(mut t) = table() {
            t.hold(4, self.id, thread(), &mark.0);
        }
    }
    pub fn needed() -> bool {
        status(2) != 0
    }
}
impl Drop for Holder {
    fn drop(&mut self) {
        if let Ok(mut t) = table() {
            t.hold(5, self.id, 0, &[]);
        }
    }
}
#[derive(Debug)]
pub struct Batch(u64);
impl Batch {
    pub fn open() -> Self {
        Self(table().map_or(u64::MAX, |mut t| t.hold(3, 0, 0, &[])))
    }
}
impl Drop for Batch {
    fn drop(&mut self) {
        if let Ok(mut t) = table() {
            t.hold(6, self.0, 0, &[]);
        }
    }
}
#[derive(Debug, Default)]
pub struct Keep {
    _held: Option<Holder>,
}
impl Keep {
    pub fn of(colors: impl FnOnce(&mut WideMark)) -> Self {
        let mut mark = WideMark::default();
        colors(&mut mark);
        let id = table().map_or(u64::MAX, |mut t| t.hold(1, 0, 0, &mark.0));
        Self {
            _held: (id != 0).then(|| Holder { id, thread: None }),
        }
    }
}
impl Clone for Keep {
    fn clone(&self) -> Self {
        Self {
            _held: self._held.as_ref().map(|h| Holder {
                thread: None,
                id: table().map_or(u64::MAX, |mut t| t.hold(2, h.id, 0, &[])),
            }),
        }
    }
}
impl PartialEq for Keep {
    fn eq(&self, _: &Keep) -> bool {
        true
    }
}

pub(in crate::style) fn stale(id: u16) {
    static SEEN: Mutex<[u64; 1024]> = Mutex::new([0; 1024]);
    if SEEN.lock().is_ok_and(
        |mut seen| match k::ks_wide_stale(id.into(), &mut *seen).unwrap() {
            1 => true,
            2 => false,
            _ => panic!("invalid stale diagnostic buffer"),
        },
    ) {
        crate::diagnostic(format_args!("{}", message(2, id, &[], "")));
    }
    debug_assert!(false, "{}", message(3, id, &[], ""));
}
