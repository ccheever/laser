// Appended to a scratch copy of src/window.rs as a child module while the
// crate's and the engine's tests run, one at a time. The copy wraps the
// turn's gates and the window's queue and seek; each hook appends one record
// of 160 words to the harvest's log, without allocating (a test may refuse
// the allocator):
//   1 gate: writer, document, epoch, outcome (0 open, 1 busy, 3 phase,
//     12 exhausted), the epoch published
//   2 effects: held, added, limit, refused
//   3 retire: visible
//   4 finish: door, fault (20 stale scope, 12 exhausted)
//   5 enter: open, parent (packed bits+1, 0 for none), refused
//   6 optional: fault code, optional
//   7 queue: kind, status, start, end, -, -, -, -, -, -, state before (10
//     words at 11), state after (10 at 21), the request queued last (31, 32)
//   8 seek: kind, status, start, end, request taken, first, anchor (packed,
//     0 for the window's end), planned, members before, members after,
//     state before (11..21), after (21..31), members of the visible range
//     before (32..96) and after (96..160)
// A window whose visible range exceeds 64 rows is not recorded.
use super::*;
extern crate std;
use core::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::io::Write;

static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
const LOG: &str = "K_SESSION_LOG_PATH";
const WORDS: usize = 160;
const MEMBERS: u32 = 64;
// The seek's plan, set inside the original once its anchor is chosen.
static FIRST: AtomicU64 = AtomicU64::new(0);
static ANCHOR: AtomicU64 = AtomicU64::new(0);
static PLANNED: AtomicU64 = AtomicU64::new(0);

fn write(r: &[u64; WORDS]) {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut bytes = [0u8; WORDS * 8];
    for (k, w) in r.iter().enumerate() {
        bytes[k * 8..k * 8 + 8].copy_from_slice(&w.to_le_bytes());
    }
    let mut f = std::fs::OpenOptions::new()
        .append(true)
        .create(true)
        .open(LOG)
        .expect("session log");
    f.write_all(&bytes).expect("session log");
}

fn record(tag: u64, words: &[u64]) {
    let mut r = [0u64; WORDS];
    r[0] = tag;
    r[1..1 + words.len()].copy_from_slice(words);
    write(&r);
}

// Each fault's status code (types.lsrk).
fn code(fault: CoreFault) -> u64 {
    match fault {
        CoreFault::DivByZero => 1,
        CoreFault::CycleDetected => 2,
        CoreFault::InvalidPhase => 3,
        CoreFault::StepBudgetExceeded => 4,
        CoreFault::DepthBudgetExceeded => 5,
        CoreFault::InvalidOpcode => 6,
        CoreFault::UnsupportedOpcode => 7,
        CoreFault::TypeMismatch => 8,
        CoreFault::StackUnderflow => 9,
        CoreFault::OutOfBounds => 10,
        CoreFault::AllocationRefused => 11,
        CoreFault::ResourceExhausted => 12,
        CoreFault::InvalidPlan => 13,
        CoreFault::MalformedRecord => 14,
        CoreFault::MalformedStyle => 15,
        CoreFault::IntegerOverflow => 16,
        CoreFault::StaleSlot => 17,
        CoreFault::StaleBase => 18,
        CoreFault::BudgetExceeded => 19,
        CoreFault::StaleScope => 20,
        CoreFault::LayoutRefused(_) => 21,
    }
}
fn status(r: &Result<(), CoreFault>) -> u64 {
    r.map_or_else(code, |()| 0)
}
pub(crate) fn pack(id: Option<SlotId>) -> u64 {
    id.map_or(0, |id| id.bits() + 1)
}

pub(crate) fn gate(writer: bool, document: bool, epoch: u64, r: &Result<u64, crate::CoreVerdict>) {
    use crate::{CoreVerdict, RefusalCause};
    let (outcome, published) = match r {
        Ok(e) => (0, *e),
        Err(CoreVerdict::Door(crate::DoorVerdict::Busy)) => (1, 0),
        Err(CoreVerdict::Refused(RefusalCause::Fault(CoreFault::InvalidPhase))) => (3, 0),
        Err(CoreVerdict::ResourceExhausted) => (12, 0),
        Err(_) => (99, 0),
    };
    record(1, &[writer as u64, document as u64, epoch, outcome, published]);
}
pub(crate) fn effects(held: usize, added: usize, limit: usize, refused: bool) {
    record(2, &[held as u64, added as u64, limit as u64, refused as u64]);
}
pub(crate) fn retire(visible: bool) {
    record(3, &[visible as u64]);
}
pub(crate) fn finish(door: bool, fault: CoreFault) {
    record(4, &[door as u64, code(fault)]);
}
pub(crate) fn enter(open: Option<SlotId>, parent: Option<SlotId>, refused: bool) {
    record(5, &[pack(open), pack(parent), refused as u64]);
}
pub(crate) fn optional(fault: CoreFault, optional: bool) {
    record(6, &[code(fault), optional as u64]);
}
pub(crate) fn plan(first: u32, anchor: SlotId) {
    FIRST.store(u64::from(first), Relaxed);
    ANCHOR.store(if anchor == WINDOW_END { 0 } else { anchor.bits() + 1 }, Relaxed);
    PLANNED.store(1, Relaxed);
}

// The window's ten words as session/window.lsrk lays them out.
fn state(w: &Window) -> [u64; 10] {
    let mut s = [0u64; 10];
    s[0] = u64::from(w.len);
    s[1] = u64::from(w.visible.start);
    s[2] = u64::from(w.visible.end);
    s[3] = w.version;
    for (k, q) in w.pending.iter().enumerate() {
        s[4 + 2 * k] = q.head;
        s[5 + 2 * k] = q.tail;
    }
    s
}
fn members(w: &Window, into: &mut [u64]) -> Option<u64> {
    let n = w.visible.end - w.visible.start;
    if n > MEMBERS {
        return None;
    }
    for (k, index) in w.visible.clone().enumerate() {
        into[k] = pack(w.member(index));
    }
    Some(u64::from(n))
}

impl Turn<'_> {
    pub fn queue_window(&mut self, root: SlotId, kind: WindowRequest, range: Range<u32>) -> Result<(), CoreFault> {
        let before = self.session.window(root).map(state);
        let r = self.queue_window_original(root, kind, range.clone());
        if let (Some(before), Some(w)) = (before, self.session.window(root)) {
            let mut rec = [0u64; WORDS];
            rec[0] = 7;
            rec[1] = kind as u64;
            rec[2] = status(&r);
            rec[3] = u64::from(range.start);
            rec[4] = u64::from(range.end);
            rec[11..21].copy_from_slice(&before);
            rec[21..31].copy_from_slice(&state(w));
            let q = &w.pending[kind as usize];
            if let Some(last) = q.tail.checked_sub(1).and_then(|t| q.rows.get(t)) {
                rec[31] = u64::from(last.start);
                rec[32] = u64::from(last.end);
            }
            write(&rec);
        }
        r
    }
}

impl Document<'_, '_> {
    pub(super) fn apply(
        &mut self,
        kind: WindowRequest,
        render: &mut impl FnMut(u32) -> Result<(LayoutKind, String), CoreFault>,
    ) -> Result<(), CoreFault> {
        let mut rec = [0u64; WORDS];
        let mut fits = false;
        if let Some(w) = self.turn.session.window(self.root) {
            rec[11..21].copy_from_slice(&state(w));
            let q = &w.pending[kind as usize];
            if let Some(next) = q.rows.get(q.head) {
                rec[5] = 1;
                rec[3] = u64::from(next.start);
                rec[4] = u64::from(next.end);
            }
            if let Some(n) = members(w, &mut rec[32..96]) {
                rec[9] = n;
                fits = true;
            }
        }
        PLANNED.store(0, Relaxed);
        let r = self.apply_original(kind, render);
        rec[0] = 8;
        rec[1] = kind as u64;
        rec[2] = status(&r);
        rec[6] = FIRST.load(Relaxed);
        rec[7] = ANCHOR.load(Relaxed);
        rec[8] = PLANNED.load(Relaxed);
        if let Some(w) = self.turn.session.window(self.root) {
            rec[21..31].copy_from_slice(&state(w));
            match members(w, &mut rec[96..160]) {
                Some(n) => rec[10] = n,
                None => fits = false,
            }
        } else {
            fits = false;
        }
        if fits {
            write(&rec);
        }
        r
    }
}
