// Appended to a scratch copy of src/keyed.rs as a child module while the
// crate's own tests run, one test at a time. The copy renames
// `KeyedCollection::validate` and `Turn::replace_order` `*_original`,
// unchanged, and calls `seen` first in `apply_keyed`. Nothing here
// allocates: tests that refuse the allocator also run these.
//
// Validation record: 1, the edit count, the collection's length, whether
// the base matches, the status, the rows read, then four words an edit as
// keyed/receipt.lsrk takes them.
//
// Reconciliation record: 2, the held and wanted row counts, the key count,
// the status, the keys compared, whether a receipt was applied and its edit
// count, the held rows' key ids and field hashes, the wanted rows' key ids
// and field hashes, then three words an edit Rust made: 1 insert (place,
// place), 2 update (held index), 3 delete (held index), 4 move (held index,
// place). A row without a string key is not recorded: the host refuses it.
use super::*;
extern crate std;
use core::hash::{Hash, Hasher};
use std::io::Write;
use std::sync::Mutex;

// The harvest writes the log's path here.
const LOG: &str = "K_KEYED_LOG_PATH";
const ROOM: usize = 1 << 18;
const TABLE: usize = 1 << 17;

struct Rec {
    words: [u64; ROOM],
    len: usize,
    armed: bool,
    held: usize,
    ids: [u64; 1 << 15],
    // Key interning: (stamp, hash, id) by open addressing.
    keys: [(u64, u64, u64); TABLE],
    stamp: u64,
    next: u64,
}
static REC: Mutex<Rec> = Mutex::new(Rec {
    words: [0; ROOM],
    len: 0,
    armed: false,
    held: 0,
    ids: [0; 1 << 15],
    keys: [(0, 0, 0); TABLE],
    stamp: 0,
    next: 0,
});

struct Fnv(u64);
impl Hasher for Fnv {
    fn finish(&self) -> u64 {
        self.0
    }
    fn write(&mut self, bytes: &[u8]) {
        for b in bytes {
            self.0 = (self.0 ^ u64::from(*b)).wrapping_mul(0x100000001b3);
        }
    }
}
fn fields_hash(fields: &[Scalar]) -> u64 {
    let mut h = Fnv(0xcbf29ce484222325);
    fields.len().hash(&mut h);
    for f in fields {
        core::mem::discriminant(f).hash(&mut h);
        f.with_bytes(|b| {
            b.len().hash(&mut h);
            h.write(b)
        });
    }
    h.finish()
}
fn intern(r: &mut Rec, key: &str) -> u64 {
    let mut h = Fnv(0xcbf29ce484222325);
    h.write(key.as_bytes());
    let hash = h.finish();
    let mut at = (hash as usize) & (TABLE - 1);
    loop {
        let (stamp, held, id) = r.keys[at];
        if stamp != r.stamp {
            r.keys[at] = (r.stamp, hash, r.next);
            r.next += 1;
            return r.next - 1;
        }
        if held == hash {
            return id;
        }
        at = (at + 1) & (TABLE - 1);
    }
}
fn code(r: &Result<(), CoreFault>) -> u64 {
    match r {
        Ok(()) => 0,
        Err(CoreFault::TypeMismatch) => 8,
        Err(CoreFault::OutOfBounds) => 10,
        Err(CoreFault::AllocationRefused) => 11,
        Err(CoreFault::InvalidPlan) => 13,
        Err(CoreFault::IntegerOverflow) => 16,
        Err(CoreFault::StaleBase) => 18,
        Err(_) => 99,
    }
}
fn flush(words: &[u64]) {
    let mut f = std::fs::OpenOptions::new().create(true).append(true).open(LOG).unwrap();
    let mut buf = [0u8; 4096];
    for chunk in words.chunks(512) {
        for (i, v) in chunk.iter().enumerate() {
            buf[i * 8..i * 8 + 8].copy_from_slice(&v.to_le_bytes());
        }
        f.write_all(&buf[..chunk.len() * 8]).unwrap();
    }
}
fn text_key(fields: &[Scalar], key: usize) -> Option<&str> {
    match fields.get(key) {
        Some(Scalar::Utf8(s)) => Some(s.as_str()),
        _ => None,
    }
}
fn pack(id: SlotId) -> u64 {
    id.bits() + 1
}

impl KeyedCollection {
    pub(super) fn validate(&self, receipt: &KeyedReceipt) -> Result<(), CoreFault> {
        let reads = self.row_reads();
        let result = self.validate_original(receipt);
        let n = receipt.edits.len();
        if 6 + 4 * n > ROOM {
            return result;
        }
        let mut r = REC.lock().unwrap_or_else(|e| e.into_inner());
        let w = &mut r.words;
        w[0] = 1;
        w[1] = n as u64;
        w[2] = u64::from(self.order.len());
        w[3] = u64::from(self.base == receipt.base);
        w[4] = code(&result);
        w[5] = self.row_reads() - reads;
        let key = self.schema.key_field;
        let held = |id: &SlotId| self.rows.get(id.bits());
        for (i, edit) in receipt.edits.iter().enumerate() {
            let (kind, row, arg, facts) = match edit {
                KeyedEdit::Insert { at, fields } => (1, 0, u64::from(*at), u64::from(self.check(fields).is_ok())),
                KeyedEdit::Update { id, fields } => {
                    let fit = self.check(fields).is_ok();
                    let row = held(id);
                    let same = fit && row.is_some_and(|row| row.fields[key] == fields[key]);
                    (2, pack(*id), 0, u64::from(fit) | u64::from(row.is_some()) << 1 | u64::from(same) << 2)
                }
                KeyedEdit::Delete(id) => (3, pack(*id), 0, u64::from(held(id).is_some()) << 1),
                KeyedEdit::Move { id, dest_after_removal } => {
                    (4, pack(*id), u64::from(*dest_after_removal), u64::from(held(id).is_some()) << 1)
                }
                KeyedEdit::MoveBefore { id, anchor } => (
                    5,
                    pack(*id),
                    anchor.map_or(0, pack),
                    u64::from(held(id).is_some()) << 1 | u64::from(anchor.is_some_and(|a| held(&a).is_some())) << 3,
                ),
            };
            w[6 + 4 * i..10 + 4 * i].copy_from_slice(&[kind, row, arg, facts]);
        }
        flush(&w[..6 + 4 * n]);
        result
    }
}

// Rust's receipt, if a reconciliation armed the record.
pub(super) fn seen(receipt: &KeyedReceipt, compared: u64) {
    let mut guard = REC.lock().unwrap_or_else(|e| e.into_inner());
    let r = &mut *guard;
    if !r.armed {
        return;
    }
    r.armed = false;
    let e = receipt.edits.len();
    if r.len + 3 * e > ROOM {
        return;
    }
    r.words[5] = compared - r.words[5];
    r.words[6] = 1;
    r.words[7] = e as u64;
    let held = r.held;
    let index = |ids: &[u64], id: SlotId| ids[..held].iter().position(|&x| x == id.bits()).unwrap() as u64;
    for (k, edit) in receipt.edits.iter().enumerate() {
        let rec = match edit {
            KeyedEdit::Insert { at, .. } => [1, u64::from(*at), u64::from(*at)],
            KeyedEdit::Update { id, .. } => [2, index(&r.ids, *id), 0],
            KeyedEdit::Delete(id) => [3, index(&r.ids, *id), 0],
            KeyedEdit::Move { id, dest_after_removal } => [4, index(&r.ids, *id), u64::from(*dest_after_removal)],
            KeyedEdit::MoveBefore { .. } => [99, 0, 0],
        };
        let at = r.len + 3 * k;
        r.words[at..at + 3].copy_from_slice(&rec);
    }
    let len = r.len + 3 * e;
    flush(&r.words[..len]);
}

impl Turn<'_> {
    pub(super) fn replace_order(&mut self, parent: SlotId, rows: Vec<Vec<Scalar>>) -> Result<(), CoreFault> {
        let compared = self.table_work().read().keys_compared;
        let mut record = false;
        if let Some(current) = self.collection(parent) {
            let key = current.schema.key_field;
            let n = current.order().len() as usize;
            let m = rows.len();
            let mut guard = REC.lock().unwrap_or_else(|e| e.into_inner());
            let r = &mut *guard;
            if 8 + 2 * (n + m) <= ROOM && n <= r.ids.len() {
                r.stamp += 1;
                r.next = 0;
                record = true;
                for (i, id) in current.iter().enumerate() {
                    let fields = current.rows.get(id.bits()).unwrap().fields();
                    let Some(k) = text_key(fields, key) else {
                        record = false;
                        break;
                    };
                    let k = intern(r, k);
                    r.words[8 + i] = k;
                    r.words[8 + n + i] = fields_hash(fields);
                    r.ids[i] = id.bits();
                }
                for (j, row) in rows.iter().enumerate() {
                    if !record {
                        break;
                    }
                    let Some(k) = text_key(row, key) else {
                        record = false;
                        break;
                    };
                    let k = intern(r, k);
                    r.words[8 + 2 * n + j] = k;
                    r.words[8 + 2 * n + m + j] = fields_hash(row);
                }
                if record {
                    r.words[..8].copy_from_slice(&[2, n as u64, m as u64, r.next, 0, compared, 0, 0]);
                    r.len = 8 + 2 * (n + m);
                    r.held = n;
                    r.armed = true;
                }
            }
        }
        let result = self.replace_order_original(parent, rows);
        if record {
            let mut guard = REC.lock().unwrap_or_else(|e| e.into_inner());
            let r = &mut *guard;
            if r.armed {
                // No receipt: Rust refused or found nothing to change.
                r.armed = false;
                r.words[4] = code(&result);
                r.words[5] = self.table_work().read().keys_compared - r.words[5];
                let len = r.len;
                flush(&r.words[..len]);
            }
        }
        result
    }
}
