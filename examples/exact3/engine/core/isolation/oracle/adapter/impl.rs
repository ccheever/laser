// The adapter's table and turn (replacing the original's from `struct
// SlotUsage` through `impl SubArenaTurn`): K holds the table's state, each
// arena's counts and quotas, the quarantined batches, the slot lists'
// positions and the poison table (isolation/arena.lsrk, poison.lsrk); Rust
// keeps the slot usage map (owner, position, field lengths), the undo log,
// the ledger and the session's turn.

#[derive(Clone, Debug, PartialEq, Eq)]
struct SlotUsage {
    owner: SubArenaId,
    slot_pos: usize,
    lengths: [u32; LIVE_BYTE_FIELDS],
}

impl SlotUsage {
    fn total_bytes(&self) -> usize {
        self.lengths.iter().map(|&n| n as usize).sum()
    }
}

/// An arena's seven K words and its slots, packed as `bits() + 1`.
#[derive(Clone, Debug, PartialEq, Eq)]
struct ArenaEntry {
    k: [u64; 7],
    slots: Vec<u64>,
}

enum SubArenaUndo {
    SlotAllocated {
        arena: SubArenaId,
        slot: SlotId,
        bytes: usize,
    },
    BytesChanged {
        arena: SubArenaId,
        slot: SlotId,
        field_idx: usize,
        prev_len: u32,
        new_len: u32,
    },
    SlotRemoved {
        arena: SubArenaId,
        incarnation: u64,
        slot: SlotId,
        usage: SlotUsage,
        quarantined_epoch: Option<u64>,
    },
    QuotaChanged {
        arena: SubArenaId,
        prev_quota: SubArenaQuota,
    },
}

/// Maximum retained poison-pill entries per session before pruning blessed records (`LLP 1222.000`).
pub const MAX_POISON_ENTRIES: usize = 1_024;

fn status(code: u32) -> Result<(), CoreFault> {
    match code {
        0 => Ok(()),
        10 => Err(CoreFault::OutOfBounds),
        11 => Err(CoreFault::AllocationRefused),
        19 => Err(CoreFault::BudgetExceeded),
        20 => Err(CoreFault::StaleScope),
        _ => panic!("K sub-arena status {code}"),
    }
}
fn profile_word(profile: SubArenaProfile) -> u64 {
    match profile {
        SubArenaProfile::FirstParty => 0,
        SubArenaProfile::Sandboxed => 1,
    }
}
fn profile_of(word: u64) -> SubArenaProfile {
    if word == 1 {
        SubArenaProfile::Sandboxed
    } else {
        SubArenaProfile::FirstParty
    }
}
// Slots lie below SLOT_LIMIT, so the packed bits never overflow.
fn pack(id: SlotId) -> u64 {
    id.bits() + 1
}
fn unpack(word: u64) -> SlotId {
    let bits = word - 1;
    SlotId {
        slot: bits as u32,
        generation: (bits >> 32) as u32,
    }
}
fn word(entry: &[u64], w: u32) -> u64 {
    core_k::core_sub_word(entry, w).unwrap()
}

/// Session-side table enforcing `SubArenaId` isolation, live-byte quotas, transactional
/// rollback, ack-quarantine reclamation, and write-ahead poison-pill quarantine.
#[derive(Default)]
pub struct SubArenaTable {
    k: [u64; 4],
    arenas: BTreeMap<SubArenaId, ArenaEntry>,
    slot_usage: BTreeMap<(u32, u32), SlotUsage>,
    batches: Vec<u64>,
    poison: Vec<u64>,
    poison_ledger: Option<Box<dyn PoisonLedger>>,
    #[cfg(test)]
    slot_vec_probes: usize,
}

impl SubArenaTable {
    /// Construct a `SubArenaTable` backed by a durable session-scoped [`PoisonLedger`]
    /// (`LLP 1210.000` D2.3, `P12`), preloading any unacknowledged or quarantined marks.
    pub fn with_poison_ledger(ledger: Box<dyn PoisonLedger>) -> Self {
        let mut table = Self::default();
        table.set_poison_ledger(ledger);
        table
    }

    fn entry(&self, id: SubArenaId) -> &[u64] {
        self.arenas.get(&id).map_or(&[] as &[u64], |e| &e.k[..])
    }

    // K refused an insert for room: the poison table doubles, up to its bound.
    fn grow_poison(&mut self) {
        let n = core_k::core_sub_state(&self.k, 3).unwrap();
        let words = core_k::core_poison_words(n + 1).unwrap() as usize;
        let size = words.max(2 * self.poison.len()).min(4 * MAX_POISON_ENTRIES);
        self.poison.resize(size.max(words), 0);
    }

    /// Attach a session-scoped [`PoisonLedger`] and merge any persisted poison marks
    /// into this table.
    pub fn set_poison_ledger(&mut self, ledger: Box<dyn PoisonLedger>) {
        for ((msg, hash), persisted) in ledger.load() {
            loop {
                let code = core_k::core_poison_merge(
                    &mut self.k,
                    &mut self.poison,
                    msg,
                    hash,
                    u64::from(persisted.unblessed_attempts),
                    persisted.quarantined,
                )
                .unwrap();
                if code != 11 {
                    status(code).unwrap();
                    break;
                }
                self.grow_poison();
            }
        }
        self.poison_ledger = Some(ledger);
    }

    fn sync_poison_ledger(&mut self) -> Result<(), CoreFault> {
        let Some(ledger) = self.poison_ledger.as_mut() else {
            return Ok(());
        };
        let n = core_k::core_sub_state(&self.k, 3).unwrap() as u32;
        let mut entries: Vec<((u64, u64), PoisonState)> = Vec::new();
        for index in 0..n {
            if !core_k::core_poison_saved(&self.k, &self.poison, index).unwrap() {
                continue;
            }
            let mut e = [0u64; 4];
            core_k::core_poison_entry(&self.k, &self.poison, index, &mut e).unwrap();
            entries.push((
                (e[0], e[1]),
                PoisonState {
                    unblessed_attempts: e[2] as u8,
                    quarantined: e[3] != 0,
                },
            ));
        }
        ledger.save(&entries)
    }

    pub fn register(
        &mut self,
        id: SubArenaId,
        profile: SubArenaProfile,
        quota: SubArenaQuota,
    ) -> Result<(), CoreFault> {
        let exists = self.arenas.contains_key(&id);
        let mut k = [0u64; 7];
        status(
            core_k::core_sub_register(
                &mut self.k,
                &mut k,
                id.0,
                exists,
                profile_word(profile),
                u64::from(quota.max_slots),
                quota.max_bytes as u64,
            )
            .unwrap(),
        )?;
        self.arenas.insert(
            id,
            ArenaEntry {
                k,
                slots: Vec::new(),
            },
        );
        Ok(())
    }

    /// Update the quota for an already-registered sub-arena on remount (`LLP 1222.000`).
    /// Refuses cross-profile updates and refuses tightening below current live usage.
    pub fn update_quota(
        &mut self,
        id: SubArenaId,
        expected_profile: SubArenaProfile,
        quota: SubArenaQuota,
    ) -> Result<(), CoreFault> {
        let Some(entry) = self.arenas.get_mut(&id) else {
            return Err(CoreFault::StaleScope);
        };
        status(core_k::core_sub_scope(&entry.k, profile_word(expected_profile)).unwrap())?;
        let (slots, bytes) = (u64::from(quota.max_slots), quota.max_bytes as u64);
        match core_k::core_sub_quota(&entry.k, slots, bytes).unwrap() {
            1 => return Ok(()),
            code => status(code)?,
        }
        status(core_k::core_sub_set_quota(&mut entry.k, slots, bytes).unwrap())
    }

    /// Remove an empty arena entry while preserving any unacknowledged quarantine
    /// tuples for accurate `aggregate_sandboxed_slots` debit on `advance_ack`.
    pub fn unregister(&mut self, id: SubArenaId) -> Result<(), CoreFault> {
        status(core_k::core_sub_unregister(self.entry(id)).unwrap())?;
        self.arenas.remove(&id);
        Ok(())
    }

    pub fn profile(&self, id: SubArenaId) -> Option<SubArenaProfile> {
        self.arenas.get(&id).map(|e| profile_of(word(&e.k, 1)))
    }

    pub fn owner_of(&self, id: SlotId) -> Option<SubArenaId> {
        self.slot_usage
            .get(&(id.slot, id.generation))
            .map(|u| u.owner)
    }

    pub fn live_slots(&self, id: SubArenaId) -> u32 {
        word(self.entry(id), 4) as u32
    }

    pub fn bytes_used(&self, id: SubArenaId) -> usize {
        word(self.entry(id), 6) as usize
    }

    pub fn aggregate_sandboxed_slots(&self) -> u32 {
        core_k::core_sub_state(&self.k, 1).unwrap() as u32
    }

    /// Write-ahead attempt mark persisted before decode/mount (`LLP 1210.000` D2.3).
    /// Returns `Err(CoreFault::StaleScope)` if already quarantined, or `Err(CoreFault)` if
    /// durable persistence fails.
    pub fn begin_widget_attempt(
        &mut self,
        message_id: u64,
        widget_hash: u64,
    ) -> Result<PoisonState, CoreFault> {
        let mut res = [0u64; 5];
        let code = loop {
            let code = core_k::core_poison_begin(
                &mut self.k,
                &mut self.poison,
                message_id,
                widget_hash,
                &mut res,
            )
            .unwrap();
            if code != 11 {
                break code;
            }
            self.grow_poison();
        };
        match code {
            0 => {}
            1 => {
                let _ = self.sync_poison_ledger();
                return Err(CoreFault::StaleScope);
            }
            code => status(code)?,
        }
        if let Err(err) = self.sync_poison_ledger() {
            core_k::core_poison_restore(
                &mut self.k,
                &mut self.poison,
                message_id,
                widget_hash,
                res[2] == 1,
                res[3],
                res[4] != 0,
            )
            .unwrap();
            return Err(err);
        }
        Ok(PoisonState {
            unblessed_attempts: res[0] as u8,
            quarantined: res[1] != 0,
        })
    }

    /// Bless a widget after post-frame `acknowledge`, resetting its failure streak.
    pub fn bless_widget(&mut self, message_id: u64, widget_hash: u64) {
        if core_k::core_poison_bless(&mut self.k, &mut self.poison, message_id, widget_hash)
            .unwrap()
        {
            let _ = self.sync_poison_ledger();
        }
    }

    /// Immediately quarantine a widget after a caught decode/quota/layout refusal.
    pub fn quarantine_widget(&mut self, message_id: u64, widget_hash: u64) {
        let code = loop {
            let code = core_k::core_poison_quarantine(
                &mut self.k,
                &mut self.poison,
                message_id,
                widget_hash,
            )
            .unwrap();
            if code != 11 {
                break code;
            }
            self.grow_poison();
        };
        if code == 1 {
            let _ = self.sync_poison_ledger();
        }
    }

    pub fn is_quarantined(&self, message_id: u64, widget_hash: u64) -> bool {
        core_k::core_poison_quarantined(&self.k, &self.poison, message_id, widget_hash).unwrap()
    }

    /// Execute one atomic `CoreSession::turn()` scoped to `arena` and `expected_profile`.
    /// Any turn or quota fault rolls back both `CoreSession` and `SubArenaTable`.
    pub fn run_turn<T>(
        &mut self,
        session: &mut CoreSession,
        arena: SubArenaId,
        expected_profile: SubArenaProfile,
        action: impl FnOnce(&mut SubArenaTurn<'_, '_>) -> Result<T, CoreFault>,
    ) -> Result<T, CoreVerdict> {
        if core_k::core_sub_scope(self.entry(arena), profile_word(expected_profile)).unwrap() != 0
        {
            return Err(CoreVerdict::Refused(crate::RefusalCause::Fault(
                CoreFault::StaleScope,
            )));
        }
        let next_epoch = session.reader().epoch().saturating_add(1);
        let mut undo = Vec::new();
        let result = session.turn(|turn| {
            let mut scoped = SubArenaTurn {
                table: self,
                turn,
                arena,
                next_epoch,
                undo: &mut undo,
            };
            action(&mut scoped)
        });
        if result.is_err() {
            self.rollback(undo);
        }
        self.debug_assert_ledger_consistent();
        result
    }

    /// Release ack-quarantined slot counts once the host acknowledges `epoch`.
    pub fn advance_ack(&mut self, epoch: u64) {
        let mut released = alloc::vec![0u64; self.batches.len()];
        let mut res = [0u64; 1];
        status(
            core_k::core_sub_ack(
                &mut self.k,
                &mut self.batches,
                &mut released,
                epoch,
                &mut res,
            )
            .unwrap(),
        )
        .unwrap();
        let mut gone: [u64; 0] = [];
        for batch in released.chunks(5).take(res[0] as usize) {
            // An arena unregistered since: only the aggregate is debited.
            let entry = match self.arenas.get_mut(&SubArenaId(batch[1] as u32)) {
                Some(e) => &mut e.k[..],
                None => &mut gone[..],
            };
            status(core_k::core_sub_release(entry, &mut self.k, batch).unwrap()).unwrap();
        }
    }

    /// Unmount every live slot owned by `arena` inside one atomic turn (for list eviction).
    pub fn evict(
        &mut self,
        session: &mut CoreSession,
        arena: SubArenaId,
    ) -> Result<(), CoreVerdict> {
        let Some(profile) = self.profile(arena) else {
            return Ok(());
        };
        self.evict_checked(session, arena, profile)
    }

    /// Profile-checked eviction: refuses with `CoreFault::StaleScope` if `arena` is owned
    /// by a different profile (`LLP 1222.000` D1).
    pub fn evict_checked(
        &mut self,
        session: &mut CoreSession,
        arena: SubArenaId,
        expected_profile: SubArenaProfile,
    ) -> Result<(), CoreVerdict> {
        let Some(entry) = self.arenas.get(&arena) else {
            return Ok(());
        };
        if core_k::core_sub_scope(&entry.k, profile_word(expected_profile)).unwrap() != 0 {
            return Err(CoreVerdict::Refused(crate::RefusalCause::Fault(
                CoreFault::StaleScope,
            )));
        }
        let ids: Vec<SlotId> = entry.slots.iter().map(|&w| unpack(w)).collect();
        if ids.is_empty() {
            return Ok(());
        }
        self.run_turn(session, arena, expected_profile, |t| {
            for id in ids.into_iter().rev() {
                t.remove(id)?;
            }
            Ok(())
        })?;
        debug_assert_eq!(self.bytes_used(arena), 0);
        Ok(())
    }

    fn detach_slot_at(
        slot_usage: &mut BTreeMap<(u32, u32), SlotUsage>,
        slots: &mut Vec<u64>,
        pos: usize,
    ) -> usize {
        if pos >= slots.len() {
            return 0;
        }
        let len = slots.len() as u32;
        let moved = core_k::core_sub_detach(slots, len, pos as u32).unwrap();
        slots.pop();
        if moved != 0 {
            let moved = unpack(moved);
            if let Some(moved_usage) = slot_usage.get_mut(&(moved.slot, moved.generation)) {
                moved_usage.slot_pos = pos;
            }
        }
        1
    }

    #[cfg(test)]
    fn slot_index_consistent(&self, arena: SubArenaId) -> bool {
        let Some(entry) = self.arenas.get(&arena) else {
            return true;
        };
        entry.slots.iter().enumerate().all(|(pos, &slot)| {
            let slot = unpack(slot);
            self.slot_usage
                .get(&(slot.slot, slot.generation))
                .is_some_and(|u| u.owner == arena && u.slot_pos == pos)
        })
    }

    fn rollback(&mut self, mut undo: Vec<SubArenaUndo>) {
        while let Some(step) = undo.pop() {
            match step {
                SubArenaUndo::SlotAllocated { arena, slot, bytes } => {
                    let removed = self.slot_usage.remove(&(slot.slot, slot.generation));
                    if let Some(entry) = self.arenas.get_mut(&arena) {
                        status(
                            core_k::core_sub_uncreate(&mut entry.k, &mut self.k, bytes as u64)
                                .unwrap(),
                        )
                        .unwrap();
                        if let Some(pos) = removed.map(|u| u.slot_pos) {
                            let probes =
                                Self::detach_slot_at(&mut self.slot_usage, &mut entry.slots, pos);
                            #[cfg(test)]
                            {
                                self.slot_vec_probes += probes;
                            }
                            let _ = probes;
                        }
                    }
                }
                SubArenaUndo::BytesChanged {
                    arena,
                    slot,
                    field_idx,
                    prev_len,
                    new_len,
                } => {
                    if let Some(usage) = self.slot_usage.get_mut(&(slot.slot, slot.generation)) {
                        usage.lengths[field_idx] = prev_len;
                    }
                    if let Some(entry) = self.arenas.get_mut(&arena) {
                        status(
                            core_k::core_sub_unchange(
                                &mut entry.k,
                                u64::from(prev_len),
                                u64::from(new_len),
                            )
                            .unwrap(),
                        )
                        .unwrap();
                    }
                }
                SubArenaUndo::SlotRemoved {
                    arena,
                    incarnation,
                    slot,
                    mut usage,
                    quarantined_epoch,
                } => {
                    let restored_bytes = usage.total_bytes();
                    if let Some(entry) = self.arenas.get_mut(&arena) {
                        let len = entry.slots.len();
                        entry.slots.push(0);
                        let moved = core_k::core_sub_restore(
                            &mut entry.slots,
                            len as u32,
                            usage.slot_pos as u32,
                            pack(slot),
                        )
                        .unwrap();
                        if moved != 0 {
                            let moved = unpack(moved);
                            if let Some(moved_usage) =
                                self.slot_usage.get_mut(&(moved.slot, moved.generation))
                            {
                                moved_usage.slot_pos = len;
                            }
                        } else {
                            usage.slot_pos = len;
                        }
                        self.slot_usage.insert((slot.slot, slot.generation), usage);
                        status(
                            core_k::core_sub_unremove(
                                &mut entry.k,
                                &mut self.k,
                                &mut self.batches,
                                arena.0,
                                incarnation,
                                restored_bytes as u64,
                                quarantined_epoch.is_some(),
                                quarantined_epoch.unwrap_or(0),
                            )
                            .unwrap(),
                        )
                        .unwrap();
                    } else {
                        self.slot_usage.insert((slot.slot, slot.generation), usage);
                    }
                }
                SubArenaUndo::QuotaChanged { arena, prev_quota } => {
                    if let Some(entry) = self.arenas.get_mut(&arena) {
                        status(
                            core_k::core_sub_set_quota(
                                &mut entry.k,
                                u64::from(prev_quota.max_slots),
                                prev_quota.max_bytes as u64,
                            )
                            .unwrap(),
                        )
                        .unwrap();
                    }
                }
            }
        }
    }

    fn debug_assert_ledger_consistent(&self) {
        #[cfg(debug_assertions)]
        {
            for (&arena, entry) in &self.arenas {
                let sum: usize = self
                    .slot_usage
                    .values()
                    .filter(|u| u.owner == arena)
                    .map(SlotUsage::total_bytes)
                    .sum();
                debug_assert_eq!(word(&entry.k, 6) as usize, sum);
                debug_assert_eq!(word(&entry.k, 4) as usize, entry.slots.len());
                for (pos, &slot) in entry.slots.iter().enumerate() {
                    let slot = unpack(slot);
                    let usage = self
                        .slot_usage
                        .get(&(slot.slot, slot.generation))
                        .expect("live slot must have SlotUsage");
                    debug_assert_eq!(usage.owner, arena);
                    debug_assert_eq!(usage.slot_pos, pos);
                }
            }
        }
    }
}

/// Scoped turn handle enforcing `SubArenaId` ownership and live-byte quotas on every operation.
pub struct SubArenaTurn<'a, 'b> {
    table: &'a mut SubArenaTable,
    turn: &'a mut Turn<'b>,
    arena: SubArenaId,
    next_epoch: u64,
    undo: &'a mut Vec<SubArenaUndo>,
}

impl<'a, 'b> SubArenaTurn<'a, 'b> {
    pub fn arena(&self) -> SubArenaId {
        self.arena
    }

    fn check_replace_bytes(
        &mut self,
        id: SlotId,
        field_idx: usize,
        new_len: usize,
    ) -> Result<(u32, u32, usize), CoreFault> {
        let usage = self.table.slot_usage.get(&(id.slot, id.generation));
        let owned = usage.is_some_and(|u| u.owner == self.arena);
        let prev_u32 = usage.map_or(0, |u| u.lengths[field_idx]);
        let mut res = [0u64; 1];
        status(
            core_k::core_sub_replace(
                self.table.entry(self.arena),
                owned,
                u64::from(prev_u32),
                new_len as u64,
                &mut res,
            )
            .unwrap(),
        )?;
        self.undo.try_reserve(1)?;
        Ok((prev_u32, new_len as u32, res[0] as usize))
    }

    fn record_replace_bytes(
        &mut self,
        id: SlotId,
        field_idx: usize,
        prev_len: u32,
        new_len: u32,
        next_total: usize,
    ) {
        if let Some(usage) = self.table.slot_usage.get_mut(&(id.slot, id.generation)) {
            usage.lengths[field_idx] = new_len;
        }
        if let Some(entry) = self.table.arenas.get_mut(&self.arena) {
            status(core_k::core_sub_set_bytes(&mut entry.k, next_total as u64).unwrap()).unwrap();
        }
        self.undo.push(SubArenaUndo::BytesChanged {
            arena: self.arena,
            slot: id,
            field_idx,
            prev_len,
            new_len,
        });
    }

    pub fn set_quota(&mut self, quota: SubArenaQuota) -> Result<(), CoreFault> {
        let entry = self
            .table
            .arenas
            .get(&self.arena)
            .ok_or(CoreFault::StaleScope)?;
        let (slots, bytes) = (u64::from(quota.max_slots), quota.max_bytes as u64);
        match core_k::core_sub_quota(&entry.k, slots, bytes).unwrap() {
            1 => return Ok(()),
            code => status(code)?,
        }
        let prev_quota = SubArenaQuota {
            max_slots: word(&entry.k, 2) as u32,
            max_bytes: word(&entry.k, 3) as usize,
        };
        self.undo.try_reserve(1)?;
        if let Some(entry) = self.table.arenas.get_mut(&self.arena) {
            status(core_k::core_sub_set_quota(&mut entry.k, slots, bytes).unwrap())?;
        }
        self.undo.push(SubArenaUndo::QuotaChanged {
            arena: self.arena,
            prev_quota,
        });
        Ok(())
    }

    pub fn create_text(&mut self, text: &str) -> Result<SlotId, CoreFault> {
        let bytes = text.len();
        status(
            core_k::core_sub_admit(self.table.entry(self.arena), &self.table.k, bytes as u64)
                .unwrap(),
        )?;
        self.undo.try_reserve(1)?;
        let id = self.turn.create_text(text)?;
        let entry = self
            .table
            .arenas
            .get_mut(&self.arena)
            .ok_or(CoreFault::StaleScope)?;
        status(core_k::core_sub_created(&mut entry.k, &mut self.table.k, bytes as u64).unwrap())?;
        let slot_pos = entry.slots.len();
        entry.slots.push(pack(id));
        let mut lengths = [0u32; LIVE_BYTE_FIELDS];
        lengths[0] = bytes as u32;
        self.table.slot_usage.insert(
            (id.slot, id.generation),
            SlotUsage {
                owner: self.arena,
                slot_pos,
                lengths,
            },
        );
        self.undo.push(SubArenaUndo::SlotAllocated {
            arena: self.arena,
            slot: id,
            bytes,
        });
        Ok(id)
    }

    pub fn set_text(&mut self, id: SlotId, text: &str) -> Result<(), CoreFault> {
        let (prev_len, new_len, next) = self.check_replace_bytes(id, 0, text.len())?;
        self.turn.set_text(id, text)?;
        self.record_replace_bytes(id, 0, prev_len, new_len, next);
        Ok(())
    }

    pub fn set_string_property(
        &mut self,
        id: SlotId,
        kind: crate::scene_delta::StringProperty,
        value: &str,
    ) -> Result<(), CoreFault> {
        let field_idx = 1 + (kind as usize);
        let (prev_len, new_len, next) = self.check_replace_bytes(id, field_idx, value.len())?;
        self.turn.set_string_property(id, kind, value)?;
        self.record_replace_bytes(id, field_idx, prev_len, new_len, next);
        Ok(())
    }

    pub fn clear_string_property(
        &mut self,
        id: SlotId,
        kind: crate::scene_delta::StringProperty,
    ) -> Result<(), CoreFault> {
        let field_idx = 1 + (kind as usize);
        let (prev_len, new_len, next) = self.check_replace_bytes(id, field_idx, 0)?;
        self.turn.clear_string_property(id, kind)?;
        self.record_replace_bytes(id, field_idx, prev_len, new_len, next);
        Ok(())
    }

    pub fn set_role(&mut self, id: SlotId, role: Option<u32>) -> Result<(), CoreFault> {
        if self.table.owner_of(id) != Some(self.arena) {
            return Err(CoreFault::StaleScope);
        }
        self.turn.set_role(id, role)
    }

    pub fn remove(&mut self, id: SlotId) -> Result<(), CoreFault> {
        if self.table.owner_of(id) != Some(self.arena) {
            return Err(CoreFault::StaleScope);
        }
        self.undo.try_reserve(1)?;
        let was_visible = self.turn.is_slot_published(id);
        self.turn.remove(id)?;
        let usage = self
            .table
            .slot_usage
            .remove(&(id.slot, id.generation))
            .ok_or(CoreFault::StaleScope)?;
        let refunded_bytes = usage.total_bytes();
        let quarantined_epoch = if was_visible {
            Some(self.next_epoch)
        } else {
            None
        };
        let mut incarnation = 0u64;
        if let Some(entry) = self.table.arenas.get_mut(&self.arena) {
            incarnation = word(&entry.k, 0);
            loop {
                let code = core_k::core_sub_removed(
                    &mut entry.k,
                    &mut self.table.k,
                    &mut self.table.batches,
                    self.arena.0,
                    refunded_bytes as u64,
                    self.next_epoch,
                    was_visible,
                )
                .unwrap();
                if code != 11 {
                    break;
                }
                // The batches are full: they double, as Rust's list did.
                let words = core_k::core_sub_batches_words(&self.table.k).unwrap() as usize;
                let size = words.max(2 * self.table.batches.len());
                self.table.batches.resize(size, 0);
            }
            let probes = SubArenaTable::detach_slot_at(
                &mut self.table.slot_usage,
                &mut entry.slots,
                usage.slot_pos,
            );
            #[cfg(test)]
            {
                self.table.slot_vec_probes += probes;
            }
            let _ = probes;
        }
        self.undo.push(SubArenaUndo::SlotRemoved {
            arena: self.arena,
            incarnation,
            slot: id,
            usage,
            quarantined_epoch,
        });
        Ok(())
    }
}
