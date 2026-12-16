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
    state: [u64; 13],
    slots: Vec<u64>,
    holds: Vec<u64>,
    heads: Vec<u32>,
    removed: Vec<u32>,
    bytes: Vec<u8>,
    views: Vec<Option<Arc<WideValue>>>,
}
static TABLE: LazyLock<Mutex<Table>> = LazyLock::new(|| {
    Mutex::new(Table {
        state: [0; 13],
        slots: Vec::new(),
        holds: Vec::new(),
        heads: vec![0; WIDE_CAP],
        removed: vec![0; WIDE_CAP],
        bytes: Vec::new(),
        views: Vec::new(),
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
fn thread() -> u64 {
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
        let i = k::ks_wide_lookup(id.into(), &self.slots).unwrap();
        self.views.get(i as usize)?.clone()
    }
    fn hold(&mut self, event: u32, id: u64, thread: u64, mark: &[u64]) -> u64 {
        if event <= 3 {
            let need = (self.state[11] as usize + 1) * 67;
            if self.holds.len() < need {
                self.holds.resize(need, 0);
            }
        }
        k::ks_wide_hold(event, id, thread, mark, &mut self.state, &mut self.holds).unwrap()
    }
    pub(in crate::style) fn intern(&mut self, text: &str, v: &[u64]) -> Option<u16> {
        let need = self.state[9] as usize + 2 + text.len();
        if need > self.bytes.len() {
            self.bytes.resize(need, 0)
        }
        let rows = (self.state[7] as usize + 1).min(WIDE_CAP);
        if rows > self.views.len() {
            self.slots.resize(rows * 16, 0);
            self.views.resize(rows, None)
        }
        let result = k::ks_wide_intern(
            text.as_bytes(),
            v,
            thread(),
            &mut self.state,
            &mut self.slots,
            &mut self.holds,
            &mut self.heads,
            &mut self.removed,
            &mut self.bytes,
        )
        .unwrap();
        for &i in &self.removed[..self.state[12] as usize] {
            self.views[i as usize] = None;
        }
        if result == -1 {
            crate::diagnostic(format_args!("exact: the wide colour table is full ({WIDE_CAP} colours held); {text} refused, and the row keeps its value (LLP 1121 stage 4)"));
        }
        let id = u16::try_from(result).ok()?;
        let slot = k::ks_wide_lookup(id.into(), &self.slots).unwrap() as usize;
        if self.views[slot].is_none() {
            let r = &self.slots[slot * 16..][..16];
            let v = &r[5..];
            let css = &self.bytes[r[3] as usize..][..r[4] as usize];
            self.views[slot] = Some(Arc::new(WideValue {
                light: super::unpack(&v[1..]),
                dark: (v[0] & 1 != 0).then(|| super::unpack(&v[6..])),
                text: std::str::from_utf8(css).unwrap().into(),
                modern: [v[0] & 2 != 0, v[0] & 4 != 0],
            }));
        }
        Some(id)
    }
}
pub fn used() -> usize {
    table().map_or(0, |t| t.state[1] as usize)
}
pub fn refusals() -> u64 {
    table().map_or(0, |t| t.state[2])
}

#[derive(Debug)]
pub struct Holder {
    id: u64,
}
impl Default for Holder {
    fn default() -> Self {
        Self::new()
    }
}
impl Holder {
    pub fn new() -> Self {
        let id = table().map_or(u64::MAX, |mut t| t.hold(0, 0, thread(), &[]));
        Self { id }
    }
    pub fn publish(&self, mark: WideMark) {
        if let Ok(mut t) = table() {
            t.hold(4, self.id, thread(), &mark.0);
        }
    }
    pub fn needed() -> bool {
        used() != 0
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
            _held: (id != 0).then(|| Holder { id }),
        }
    }
}
impl Clone for Keep {
    fn clone(&self) -> Self {
        Self {
            _held: self._held.as_ref().map(|h| Holder {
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
        crate::diagnostic(format_args!("exact: wide colour {id:#06x} read after its slot was reclaimed: a holder its mark missed (LLP 1121 stage 4)"));
    }
    debug_assert!(
        false,
        "wide colour {id:#06x} read after its slot was reclaimed: a holder the mark missed"
    );
}
