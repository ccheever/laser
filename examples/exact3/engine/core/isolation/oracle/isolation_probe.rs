// Appended to a scratch copy of src/sub_arena.rs as a child module while the
// crate's and the SDUI host's tests run, one at a time. The copy renames the
// wrapped methods `*_original`, unchanged, and marks one point inside
// `create_text` (its admission passed). Each wrapper records what K is told,
// in K's layout (isolation/arena.lsrk, poison.lsrk), and what Rust decided:
// one record of 256 words, written from the stack (a test may refuse the
// allocator). Records whose lists exceed the replay's buffers are skipped.
//   1 register, 2 update_quota, 3 unregister, 4 create_text, 5 a byte
//   change's check, 6 set_quota, 7 remove, 8 advance_ack, 9 a poison
//   operation, 10 a slot list's detach.
use super::*;
extern crate std;
use core::cell::Cell;
use std::io::Write;

static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
const LOG: &str = "K_ISOLATION_LOG_PATH";
const WORDS: usize = 256;
std::thread_local! {
    static ADMITTED: Cell<bool> = const { Cell::new(false) };
}

pub(crate) fn admitted() {
    ADMITTED.with(|a| a.set(true));
}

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
        .expect("isolation log");
    f.write_all(&bytes).expect("isolation log");
}

fn code(fault: CoreFault) -> u64 {
    match fault {
        CoreFault::OutOfBounds => 10,
        CoreFault::AllocationRefused => 11,
        CoreFault::ResourceExhausted => 12,
        CoreFault::StaleSlot => 17,
        CoreFault::BudgetExceeded => 19,
        CoreFault::StaleScope => 20,
        _ => 99,
    }
}
fn status<T>(r: &Result<T, CoreFault>) -> u64 {
    r.as_ref().map_or_else(|f| code(*f), |_| 0)
}
fn prof(p: SubArenaProfile) -> u64 {
    match p {
        SubArenaProfile::FirstParty => 0,
        SubArenaProfile::Sandboxed => 1,
    }
}
fn entry(t: &SubArenaTable, id: SubArenaId) -> Option<[u64; 7]> {
    t.arenas.get(&id).map(|e| {
        [
            e.incarnation,
            prof(e.profile),
            u64::from(e.quota.max_slots),
            e.quota.max_bytes as u64,
            u64::from(e.live_slots),
            u64::from(e.quarantined_slots),
            e.bytes_used as u64,
        ]
    })
}
fn state(t: &SubArenaTable) -> [u64; 4] {
    [
        t.next_incarnation,
        u64::from(t.aggregate_sandboxed_slots),
        t.quarantined.len() as u64,
        t.poison.len() as u64,
    ]
}
fn put(r: &mut [u64; WORDS], at: usize, words: &[u64]) {
    r[at..at + words.len()].copy_from_slice(words);
}
fn batch(b: &QuarantinedBatch) -> [u64; 5] {
    [
        b.removed_epoch,
        u64::from(b.arena.0),
        b.incarnation,
        prof(b.profile),
        u64::from(b.count),
    ]
}
// The poison table in K's order (BTreeMap order is key order): false where
// it holds more than 16 entries.
fn poison(t: &SubArenaTable, r: &mut [u64; WORDS], at: usize) -> bool {
    if t.poison.len() > 16 {
        return false;
    }
    for (k, (&(msg, hash), st)) in t.poison.iter().enumerate() {
        put(
            r,
            at + 4 * k,
            &[msg, hash, u64::from(st.unblessed_attempts), u64::from(st.quarantined)],
        );
    }
    true
}

impl SubArenaTable {
    pub fn register(
        &mut self,
        id: SubArenaId,
        profile: SubArenaProfile,
        quota: SubArenaQuota,
    ) -> Result<(), CoreFault> {
        let mut r = [0u64; WORDS];
        let exists = self.arenas.contains_key(&id);
        put(&mut r, 8, &state(self));
        let res = self.register_original(id, profile, quota);
        put(
            &mut r,
            0,
            &[
                1,
                u64::from(id.0),
                u64::from(exists),
                prof(profile),
                u64::from(quota.max_slots),
                quota.max_bytes as u64,
                status(&res),
            ],
        );
        put(&mut r, 12, &state(self));
        put(&mut r, 16, &entry(self, id).unwrap_or_default());
        write(&r);
        res
    }

    pub fn update_quota(
        &mut self,
        id: SubArenaId,
        expected_profile: SubArenaProfile,
        quota: SubArenaQuota,
    ) -> Result<(), CoreFault> {
        let mut r = [0u64; WORDS];
        let before = entry(self, id);
        let res = self.update_quota_original(id, expected_profile, quota);
        put(
            &mut r,
            0,
            &[
                2,
                u64::from(before.is_some()),
                prof(expected_profile),
                u64::from(quota.max_slots),
                quota.max_bytes as u64,
                status(&res),
            ],
        );
        put(&mut r, 8, &before.unwrap_or_default());
        put(&mut r, 16, &entry(self, id).unwrap_or_default());
        write(&r);
        res
    }

    pub fn unregister(&mut self, id: SubArenaId) -> Result<(), CoreFault> {
        let mut r = [0u64; WORDS];
        let before = entry(self, id);
        let res = self.unregister_original(id);
        put(&mut r, 0, &[3, u64::from(before.is_some()), status(&res)]);
        put(&mut r, 8, &before.unwrap_or_default());
        write(&r);
        res
    }

    pub fn advance_ack(&mut self, epoch: u64) {
        let mut r = [0u64; WORDS];
        let n = self.quarantined.len();
        // The arenas the batches name, at most five.
        let mut arenas = [SubArenaId(0); 5];
        let mut m = 0;
        let mut fits = n <= 16;
        for b in &self.quarantined {
            if !arenas[..m].contains(&b.arena) {
                if m == 5 {
                    fits = false;
                    break;
                }
                arenas[m] = b.arena;
                m += 1;
            }
        }
        if fits {
            put(&mut r, 8, &state(self));
            for (k, b) in self.quarantined.iter().enumerate() {
                put(&mut r, 16 + 5 * k, &batch(b));
            }
            // Each arena, 16 words: its id + 1, whether registered, its
            // entry before and after.
            for (k, &a) in arenas[..m].iter().enumerate() {
                r[176 + 16 * k] = u64::from(a.0) + 1;
                r[177 + 16 * k] = u64::from(self.arenas.contains_key(&a));
                put(&mut r, 178 + 16 * k, &entry(self, a).unwrap_or_default());
            }
        }
        self.advance_ack_original(epoch);
        if !fits {
            return;
        }
        put(&mut r, 0, &[8, epoch, n as u64, self.quarantined.len() as u64, m as u64]);
        put(&mut r, 12, &state(self));
        for (k, b) in self.quarantined.iter().enumerate() {
            put(&mut r, 96 + 5 * k, &batch(b));
        }
        for (k, &a) in arenas[..m].iter().enumerate() {
            put(&mut r, 185 + 16 * k, &entry(self, a).unwrap_or_default());
        }
        write(&r);
    }

    pub fn begin_widget_attempt(
        &mut self,
        message_id: u64,
        widget_hash: u64,
    ) -> Result<PoisonState, CoreFault> {
        let mut r = [0u64; WORDS];
        let n = self.poison.len();
        let fits = poison(self, &mut r, 16);
        let res = self.begin_widget_attempt_original(message_id, widget_hash);
        let (a, q) = res.as_ref().map_or((0, 0), |s| (u64::from(s.unblessed_attempts), u64::from(s.quarantined)));
        put(&mut r, 0, &[9, 1, message_id, widget_hash, status(&res), a, q]);
        r[10] = n as u64;
        r[11] = self.poison.len() as u64;
        if fits && poison(self, &mut r, 80) {
            write(&r);
        }
        res
    }

    pub fn bless_widget(&mut self, message_id: u64, widget_hash: u64) {
        let mut r = [0u64; WORDS];
        let n = self.poison.len();
        let fits = poison(self, &mut r, 16);
        self.bless_widget_original(message_id, widget_hash);
        put(&mut r, 0, &[9, 2, message_id, widget_hash]);
        r[10] = n as u64;
        r[11] = self.poison.len() as u64;
        if fits && poison(self, &mut r, 80) {
            write(&r);
        }
    }

    pub fn quarantine_widget(&mut self, message_id: u64, widget_hash: u64) {
        let mut r = [0u64; WORDS];
        let n = self.poison.len();
        let fits = poison(self, &mut r, 16);
        // Whether the widget was already quarantined: Rust saves the ledger
        // only where it was not.
        let was = self
            .poison
            .get(&(message_id, widget_hash))
            .is_some_and(|s| s.quarantined);
        self.quarantine_widget_original(message_id, widget_hash);
        put(&mut r, 0, &[9, 3, message_id, widget_hash, u64::from(was)]);
        r[10] = n as u64;
        r[11] = self.poison.len() as u64;
        if fits && poison(self, &mut r, 80) {
            write(&r);
        }
    }

    pub fn is_quarantined(&self, message_id: u64, widget_hash: u64) -> bool {
        let res = self.is_quarantined_original(message_id, widget_hash);
        let mut r = [0u64; WORDS];
        let n = self.poison.len();
        if poison(self, &mut r, 16) && poison(self, &mut r, 80) {
            put(&mut r, 0, &[9, 4, message_id, widget_hash, u64::from(res)]);
            r[10] = n as u64;
            r[11] = n as u64;
            write(&r);
        }
        res
    }

    pub fn set_poison_ledger(&mut self, ledger: Box<dyn PoisonLedger>) {
        let mut r = [0u64; WORDS];
        let n = self.poison.len();
        let mut fits = poison(self, &mut r, 16);
        let loaded = ledger.load();
        if loaded.len() > 8 {
            fits = false;
        } else {
            for (k, ((msg, hash), st)) in loaded.iter().enumerate() {
                put(
                    &mut r,
                    144 + 4 * k,
                    &[*msg, *hash, u64::from(st.unblessed_attempts), u64::from(st.quarantined)],
                );
            }
        }
        r[5] = loaded.len() as u64;
        drop(loaded);
        self.set_poison_ledger_original(ledger);
        put(&mut r, 0, &[9, 5]);
        r[10] = n as u64;
        r[11] = self.poison.len() as u64;
        if fits && poison(self, &mut r, 80) {
            write(&r);
        }
    }

    pub(super) fn detach_slot_at(
        slot_usage: &mut BTreeMap<(u32, u32), SlotUsage>,
        slots: &mut Vec<SlotId>,
        pos: usize,
    ) -> usize {
        let mut r = [0u64; WORDS];
        let len = slots.len();
        let fits = len <= 32;
        if fits {
            for (k, s) in slots.iter().enumerate() {
                r[8 + k] = s.bits() + 1;
            }
        }
        let res = Self::detach_slot_at_original(slot_usage, slots, pos);
        if fits {
            let moved = if pos < slots.len() { slots[pos].bits() + 1 } else { 0 };
            put(&mut r, 0, &[10, len as u64, pos as u64, moved, res as u64]);
            for (k, s) in slots.iter().enumerate() {
                r[40 + k] = s.bits() + 1;
            }
            write(&r);
        }
        res
    }
}

impl SubArenaTurn<'_, '_> {
    pub fn create_text(&mut self, text: &str) -> Result<SlotId, CoreFault> {
        let mut r = [0u64; WORDS];
        let before = entry(self.table, self.arena);
        put(&mut r, 8, &before.unwrap_or_default());
        put(&mut r, 16, &state(self.table));
        ADMITTED.with(|a| a.set(false));
        let res = self.create_text_original(text);
        let passed = ADMITTED.with(|a| a.get());
        put(
            &mut r,
            0,
            &[4, u64::from(before.is_some()), text.len() as u64, status(&res), u64::from(passed)],
        );
        put(&mut r, 24, &entry(self.table, self.arena).unwrap_or_default());
        put(&mut r, 32, &state(self.table));
        write(&r);
        res
    }

    pub(super) fn check_replace_bytes(
        &mut self,
        id: SlotId,
        field_idx: usize,
        new_len: usize,
    ) -> Result<(u32, u32, usize), CoreFault> {
        let mut r = [0u64; WORDS];
        let usage = self.table.slot_usage.get(&(id.slot, id.generation));
        let owned = usage.is_some_and(|u| u.owner == self.arena);
        let prev = usage.map_or(0, |u| u.lengths[field_idx]);
        let before = entry(self.table, self.arena);
        let res = self.check_replace_bytes_original(id, field_idx, new_len);
        let next = res.as_ref().map_or(0, |&(_, _, n)| n as u64);
        put(
            &mut r,
            0,
            &[5, u64::from(owned), u64::from(prev), new_len as u64, u64::from(before.is_some()), status(&res), next],
        );
        put(&mut r, 8, &before.unwrap_or_default());
        write(&r);
        res
    }

    pub fn set_quota(&mut self, quota: SubArenaQuota) -> Result<(), CoreFault> {
        let mut r = [0u64; WORDS];
        let before = entry(self.table, self.arena);
        let res = self.set_quota_original(quota);
        put(
            &mut r,
            0,
            &[6, u64::from(before.is_some()), u64::from(quota.max_slots), quota.max_bytes as u64, status(&res)],
        );
        put(&mut r, 8, &before.unwrap_or_default());
        put(&mut r, 16, &entry(self.table, self.arena).unwrap_or_default());
        write(&r);
        res
    }

    pub fn remove(&mut self, id: SlotId) -> Result<(), CoreFault> {
        let mut r = [0u64; WORDS];
        let before = entry(self.table, self.arena);
        let refunded = self
            .table
            .slot_usage
            .get(&(id.slot, id.generation))
            .map_or(0, |u| u.total_bytes() as u64);
        let visible = self.turn.is_slot_published(id);
        put(&mut r, 8, &before.unwrap_or_default());
        put(&mut r, 16, &state(self.table));
        let res = self.remove_original(id);
        put(
            &mut r,
            0,
            &[
                7,
                u64::from(before.is_some()),
                refunded,
                u64::from(visible),
                self.next_epoch,
                status(&res),
                u64::from(self.arena.0),
            ],
        );
        put(&mut r, 24, &entry(self.table, self.arena).unwrap_or_default());
        put(&mut r, 32, &state(self.table));
        if let Some(b) = self.table.quarantined.last() {
            put(&mut r, 40, &batch(b));
        }
        write(&r);
        res
    }
}
