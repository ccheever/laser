//! The session's demand calls, adapted over the K port. K decides every read, write,
//! root, scope, settlement and commit; the session keeps its index of text bindings,
//! its protocol clock and the text a mounted binding stages.
use super::*;
use crate::journal::Write;
use crate::{CoreSession, Turn};
use alloc::string::String;
use core::fmt::Write as _;

fn scoped_port(kind: RootKind) -> Option<usize> {
    match kind {
        RootKind::Action => Some(0),
        RootKind::IntoView => Some(1),
        _ => None,
    }
}

impl CoreSession {
    pub fn source(&mut self, value: DemandValue) -> Result<CellId, CoreFault> {
        self.demand.define(
            None,
            Some(Sample {
                value,
                changed_at: self.clocks().0,
            }),
            None,
        )
    }
    pub fn derive(&mut self, expr: Expr) -> Result<CellId, CoreFault> {
        self.demand.define(Some(expr), None, None)
    }
    /// A retained mounted read writes its final scalar into this scene text slot. The
    /// binding is defined and indexed by its live node, or refused with nothing left: no
    /// fallible step falls between the definition and its entry (`1190/binding-lifetime`).
    pub fn text_binding(&mut self, input: CellId, node: SlotId) -> Result<CellId, CoreFault> {
        #[cfg(test)]
        let dead = self.seeds.bind_dead;
        #[cfg(not(test))]
        let dead = false;
        if !dead && !self.arena.contains(node) {
            return Err(CoreFault::StaleSlot);
        }
        let mut bound = self
            .text_bindings
            .get(node.bits())
            .cloned()
            .unwrap_or_default();
        let define = |s: &mut Self| s.demand.define(Some(Expr::Read(input)), None, Some(node));
        #[cfg(test)]
        let early = if self.seeds.define_first {
            Some(define(self)?)
        } else {
            None
        };
        #[cfg(test)]
        if core::mem::take(&mut self.seeds.refuse_binding_index) {
            return Err(CoreFault::AllocationRefused);
        }
        bound.try_reserve(1)?;
        #[cfg(test)]
        let id = match early {
            Some(id) => id,
            None => define(self)?,
        };
        #[cfg(not(test))]
        let id = define(self)?;
        bound.push(id);
        self.text_bindings.put(node.bits(), bound);
        Ok(id)
    }
    /// A removed node ends the mounted bindings that write it and leaves the index, in the
    /// removing turn and journaled with it, so no subscription outlives its node and the
    /// index holds live nodes only (`1190/binding-lifetime`).
    pub(crate) fn end_bindings(&mut self, node: SlotId) -> Result<(), CoreFault> {
        #[cfg(test)]
        if self.seeds.keep_bindings {
            return Ok(());
        }
        let Some(entry) = self.text_bindings.get(node.bits()).cloned() else {
            return Ok(());
        };
        let bound = &entry[..];
        #[cfg(test)]
        let bound = &bound[..bound.len().min(if self.seeds.release_first {
            1
        } else {
            usize::MAX
        })];
        for &id in bound {
            self.demand.exists(id)?;
            let roots = self.demand.roots(&self.evaluation.t, id, RootKind::MountedBinding);
            for _ in 0..roots {
                self.evaluation.released.try_reserve(1)?;
                self.evaluation.released.push(id.0 as u64);
                let journal = &mut self.scratch.journal;
                self.demand
                    .root(id, RootKind::MountedBinding, false, journal)?;
            }
        }
        #[cfg(test)]
        if self.seeds.keep_index {
            return Ok(());
        }
        self.scratch.journal.binding_removed(node.bits(), entry)?;
        self.text_bindings.remove(node.bits());
        Ok(())
    }
    /// Whether `id` is a binding of a live node whose removal no turn has staged.
    fn bound(&self, id: CellId, node: SlotId) -> bool {
        #[cfg(test)]
        if self.seeds.retain_staged {
            return self.arena.contains(node);
        }
        self.arena.contains(node)
            && (self.text_bindings.get(node.bits())).is_some_and(|b| b.contains(&id))
    }
    /// How many nodes the index of text bindings holds an entry for.
    #[doc(hidden)]
    pub fn text_binding_nodes(&self) -> usize {
        self.text_bindings.iter().count()
    }
    pub fn committed(&self, id: CellId) -> Option<Sample> {
        let row = self.demand.row(id)?;
        Some(Sample {
            value: DemandValue::from_words(row[2], row[3])?,
            changed_at: Revision(row[4]),
        })
    }
    pub fn demand_counters(&self) -> DemandCounters {
        #[cfg(debug_assertions)]
        {
            let mut c = [0u64; 7];
            if !self.demand.g.is_empty() {
                core_k::core_demand_read(&self.demand.g, &self.evaluation.t, &self.demand.w, 0, 7, 0, &mut c)
                    .unwrap();
            }
            DemandCounters {
                bodies_executed: c[0],
                dormant_bodies_executed: c[1],
                frontier_marks: c[2],
                early_cutoffs: c[3],
                guard_rechecks: c[4],
                retired_edges: c[5],
                notifications: c[6],
            }
        }
        #[cfg(not(debug_assertions))]
        {
            Default::default()
        }
    }
    pub fn body_count(&self, id: CellId) -> Option<u64> {
        let row = self.demand.row(id)?;
        #[cfg(debug_assertions)]
        {
            Some(row[42])
        }
        #[cfg(not(debug_assertions))]
        {
            let _ = row;
            Some(0)
        }
    }
    pub fn root_count(&self, id: CellId, kind: RootKind) -> u32 {
        self.demand.roots(&self.evaluation.t, id, kind)
    }
    pub fn direct_reads(&self, id: CellId) -> [Option<CellId>; 2] {
        let Some(row) = self.demand.row(id).filter(|r| r[2] != 0) else {
            return [None; 2];
        };
        [row[5], row[9]].map(|r| (r != 0).then(|| CellId(r as usize - 1)))
    }
    /// Notifications from the last committed settlement.
    pub fn demand_changes(&self) -> &[DemandChange] {
        &self.demand.changes
    }

    fn attach(&mut self, id: CellId, kind: RootKind) -> Result<(), CoreFault> {
        if scoped_port(kind).is_some() {
            self.evaluation.scoped.try_reserve(1)?;
            if self.demand.g.is_empty() {
                return Err(CoreFault::OutOfBounds);
            }
            let t = self.evaluation.header();
            check(core_k::core_demand_scope(&mut self.demand.g, t, &mut self.demand.w, id.0 as u64, kind as u64, true).unwrap())?;
            self.evaluation.scoped.push((id, kind));
            return Ok(());
        }
        self.evaluation.new_roots.try_reserve(1)?;
        self.evaluation.new_roots.push(id.0 as u64);
        self.demand.root(id, kind, true, &mut self.scratch.journal)
    }
    pub(crate) fn scope_mark(&self) -> usize {
        self.evaluation.scoped.len()
    }
    pub(crate) fn end_scope(&mut self, start: usize) -> Result<(), CoreFault> {
        if start > self.scope_mark() {
            return Err(CoreFault::InvalidPhase);
        }
        // As a drain, the scope ends even when an entry faults.
        let mut result = Ok(());
        for k in start..self.evaluation.scoped.len() {
            let (id, kind) = self.evaluation.scoped[k];
            if self.demand.g.is_empty() {
                result = Err(CoreFault::OutOfBounds);
                break;
            }
            let t = self.evaluation.header();
            result = check(core_k::core_demand_scope(&mut self.demand.g, t, &mut self.demand.w, id.0 as u64, kind as u64, false).unwrap());
            if result.is_err() {
                break;
            }
        }
        self.evaluation.scoped.truncate(start);
        result
    }
    pub(crate) fn root_read(
        &mut self,
        id: CellId,
        kind: RootKind,
    ) -> Result<DemandValue, CoreFault> {
        self.attach(id, kind)?;
        #[cfg(debug_assertions)]
        let live = self.root_count(id, kind) != 0;
        Ok(self
            .evaluation
            .pull(
                &mut self.demand,
                id,
                0,
                #[cfg(debug_assertions)]
                live,
            )?
            .value)
    }

    fn check_write(&self, id: CellId, value: DemandValue) -> Result<DemandValue, CoreFault> {
        if self.demand.g.is_empty() {
            return Err(CoreFault::OutOfBounds);
        }
        let (tag, word) = value.words();
        let mut old = [0u64; 2];
        check(core_k::core_demand_check_write(&self.demand.g, id.0 as u64, tag, word, &mut old).unwrap())?;
        DemandValue::from_words(old[0], old[1]).ok_or(CoreFault::InvalidPlan)
    }
    fn merge_source(&mut self, id: CellId, value: DemandValue) -> Result<(), CoreFault> {
        if self.demand.g.is_empty() {
            return Err(CoreFault::OutOfBounds);
        }
        let (tag, word) = value.words();
        let t = self.evaluation.header();
        self.demand.edit(t, &mut self.scratch.journal, |g, t, w| {
            core_k::core_demand_merge_source(g, t, w, id.0 as u64, tag, word).unwrap()
        })
    }

    fn merge_overlay(&mut self) -> Result<(), CoreFault> {
        let next = self.protocol.next_revision(self.evaluation.revision)?;
        self.end_scope(0)?;
        let mut buffer = core::mem::take(&mut self.evaluation.overlay.0);
        for (index, &(id, value)) in buffer.iter().enumerate() {
            if let Err(fault) = self.merge_source(id, value) {
                buffer.drain(..index);
                self.evaluation.overlay.0 = buffer;
                return Err(fault);
            }
        }
        self.evaluation.phase = TurnPhase::IntoView;
        self.evaluation.revision = next;
        Ok(())
    }

    pub(crate) fn settle_demand(&mut self) -> Result<(), CoreFault> {
        if self.evaluation.phase == TurnPhase::ActionSnapshot {
            self.merge_overlay()?;
        }
        self.evaluation.revision = self.protocol.next_revision(self.evaluation.revision)?;
        self.evaluation.phase = TurnPhase::FinalSettle;
        if self.demand.g.is_empty() {
            return Ok(());
        }
        let roots = core::mem::take(&mut self.evaluation.new_roots);
        let t = self.evaluation.header();
        let settled = self.demand.edit(t, &mut self.scratch.journal, |g, t, w| {
            core_k::core_demand_settle(g, t, w, &roots).unwrap()
        });
        self.evaluation.new_roots = roots;
        settled?;
        // The changes K noted, in its order.
        let n = self.evaluation.t[T_NCHG] as usize;
        let base = self.demand.changes_base();
        self.evaluation.changes.try_reserve_exact(n)?;
        for k in 0..n {
            let c = &self.demand.w[base + k * 6..base + k * 6 + 6];
            self.evaluation.changes.push(DemandChange {
                cell: CellId(c[0] as usize),
                kind: kind_of(c[1]),
                count: c[2] as u32,
                sample: Sample {
                    value: DemandValue::from_words(c[3], c[4]).ok_or(CoreFault::InvalidPlan)?,
                    changed_at: Revision(c[5]),
                },
            });
        }
        // Each mounted binding K settled stages its text, in K's order.
        let outputs = self.evaluation.t[T_NOUT] as usize;
        let base = self.demand.outputs_base();
        for k in 0..outputs {
            let at = base + k * 3;
            let (id, tag, word) = (self.demand.w[at], self.demand.w[at + 1], self.demand.w[at + 2]);
            let node = self.demand.output(CellId(id as usize))?.ok_or(CoreFault::InvalidPlan)?;
            let mut buf = String::new();
            buf.try_reserve(20)?;
            match DemandValue::from_words(tag, word).ok_or(CoreFault::InvalidPlan)? {
                DemandValue::Int(n) => {
                    write!(buf, "{n}").map_err(|_| CoreFault::AllocationRefused)?
                }
                DemandValue::Bool(b) => buf.push_str(if b { "true" } else { "false" }),
            }
            let text = self.text(&buf)?;
            self.stage(Write::Set(node, text))?;
        }
        self.evaluation
            .reconcile(&mut self.demand, &mut self.scratch.journal)?;
        Ok(())
    }

    pub(crate) fn commit_demand(&mut self) {
        if !self.demand.g.is_empty() {
            let t: &[u64] = &self.evaluation.header()[..];
            core_k::core_demand_commit(&mut self.demand.g, t, &self.demand.w).unwrap();
        }
        self.demand.changes = core::mem::take(&mut self.evaluation.changes);
    }
}

impl Turn<'_> {
    pub fn phase(&self) -> TurnPhase {
        self.session.evaluation.phase
    }
    pub fn revision(&self) -> Revision {
        self.session.evaluation.revision
    }
    pub fn read_cell(&mut self, id: CellId) -> Result<DemandValue, CoreFault> {
        self.stage(|s| s.root_read(id, RootKind::Action))
    }
    pub fn write_cell(&mut self, id: CellId, value: DemandValue) -> Result<(), CoreFault> {
        self.stage(|s| {
            s.check_write(id, value)?;
            s.evaluation.overlay.0.try_reserve(1)?;
            s.evaluation.overlay.0.push((id, value));
            Ok(())
        })
    }
    pub fn retain(&mut self, id: CellId, kind: RootKind) -> Result<(), CoreFault> {
        self.stage(|s| {
            if !matches!(
                kind,
                RootKind::Settlement | RootKind::MountedBinding | RootKind::LayoutConstraint
            ) {
                return Err(CoreFault::InvalidPlan);
            }
            // A binding whose node is gone, or whose removal this turn staged, has nothing
            // to write.
            s.demand.exists(id)?;
            let output = s.demand.output(id)?;
            if kind == RootKind::MountedBinding && output.is_some_and(|n| !s.bound(id, n)) {
                return Err(CoreFault::StaleSlot);
            }
            if kind == RootKind::MountedBinding && s.root_count(id, kind) == 0 {
                let t = s.evaluation.header();
                check(core_k::core_demand_mount(&mut s.demand.g, t, id.0 as u64).unwrap())?;
            }
            #[cfg(test)]
            if s.seeds.retain_once
                && kind == RootKind::MountedBinding
                && s.root_count(id, kind) != 0
            {
                return Ok(());
            }
            s.attach(id, kind)
        })
    }
    pub fn release(&mut self, id: CellId, kind: RootKind) -> Result<(), CoreFault> {
        self.stage(|s| {
            if matches!(kind, RootKind::Action | RootKind::IntoView) {
                return Err(CoreFault::InvalidPlan);
            }
            s.evaluation.released.try_reserve(1)?;
            s.evaluation.released.push(id.0 as u64);
            s.demand.root(id, kind, false, &mut s.scratch.journal)
        })
    }
    pub fn root_count(&self, id: CellId, kind: RootKind) -> u32 {
        self.session.root_count(id, kind)
    }
    /// Ordered direct attempts, including the read that raised the current turn's fault.
    pub fn read_trace(&self, id: CellId) -> [Option<CellId>; 2] {
        let s = &self.session;
        let mut out = [0u64; 3];
        if s.demand.g.is_empty()
            || core_k::core_demand_trace_of(&s.demand.g, &s.evaluation.t, &s.demand.w, id.0 as u64, &mut out)
                .unwrap()
                != 0
        {
            return [None; 2];
        }
        [0, 1].map(|k| (out[0] >> k & 1 != 0).then(|| CellId(out[1 + k] as usize)))
    }
    /// Closes action scope. Settlement starts after the query callback returns.
    pub fn into_view<T>(
        &mut self,
        query: impl FnOnce(&mut ViewQuery<'_, '_>) -> Result<T, CoreFault>,
    ) -> Result<T, CoreFault> {
        let result = self
            .guarded(|s| {
                if s.evaluation.phase != TurnPhase::ActionSnapshot {
                    return Err(CoreFault::InvalidPhase);
                }
                s.merge_overlay()
            })
            .and_then(|()| query(&mut ViewQuery { turn: self }));
        let cleanup = self.session.end_scope(0);
        self.guarded(|_| {
            cleanup?;
            result
        })
    }
}

pub struct ViewQuery<'a, 'session> {
    pub(crate) turn: &'a mut Turn<'session>,
}
impl ViewQuery<'_, '_> {
    pub fn root_count(&self, id: CellId, kind: RootKind) -> u32 {
        self.turn.root_count(id, kind)
    }
    pub fn read_trace(&self, id: CellId) -> [Option<CellId>; 2] {
        self.turn.read_trace(id)
    }
    pub fn revision(&self) -> Revision {
        self.turn.revision()
    }
    pub fn read_cell(&mut self, id: CellId) -> Result<DemandValue, CoreFault> {
        self.turn.guarded(|s| s.root_read(id, RootKind::IntoView))
    }
    /// Acquires one layout subscription. Release it when the collected constraint is replaced.
    pub fn layout_constraint(&mut self, id: CellId) -> Result<DemandValue, CoreFault> {
        self.turn
            .guarded(|s| s.root_read(id, RootKind::LayoutConstraint))
    }
    pub fn write_cell(&mut self, id: CellId, value: DemandValue) -> Result<(), CoreFault> {
        self.turn.guarded(|s| {
            if s.check_write(id, value)? != value {
                s.protocol.issue_query_revision()?;
                let next = s.protocol.next_revision(s.evaluation.revision)?;
                s.merge_source(id, value)?;
                s.evaluation.revision = next;
            }
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn end_scope_and_reconcile_reject_incomplete_records() {
        let mut s = CoreSession::new(1);
        let a = s.derive(Expr::Read(CellId(20))).unwrap();
        s.turn(|t| {
            let s = &mut t.session;
            s.attach(a, RootKind::IntoView)?;
            // The first candidate's IntoView count and verified revision.
            let revision = s.evaluation.revision.0;
            let c = s.demand.candidate(0);
            c[17] = 0;
            c[1] = revision;
            assert_eq!(s.end_scope(0), Err(CoreFault::InvalidPlan));
            assert_eq!(
                s.evaluation
                    .reconcile(&mut s.demand, &mut s.scratch.journal),
                Err(CoreFault::InvalidPlan)
            );
            Err::<(), _>(CoreFault::DivByZero)
        })
        .unwrap_err();
    }
    #[test]
    fn cell_and_allocator_rejournal_after_a_nested_watermark() {
        let mut s = CoreSession::new(1);
        let a = s.source(DemandValue::Int(0)).unwrap();
        s.scratch.journal.begin(DedupStamp(1));
        let set = |s: &mut CoreSession, v: i64| {
            let mut t = [0u64; 16];
            s.demand
                .edit(&mut t, &mut s.scratch.journal, |g, t, w| {
                    core_k::core_demand_set_source(g, t, w, a.0 as u64, 1, v as u64).unwrap()
                })
                .unwrap();
        };
        set(&mut s, 1);
        let outer = s.arena.allocate(&mut s.scratch.journal).unwrap();
        for _ in 0..2 {
            let mark = s.scratch.mark();
            set(&mut s, 2);
            s.arena.recycle(outer, &mut s.scratch.journal).unwrap();
            let next = s.arena.allocate(&mut s.scratch.journal).unwrap();
            assert_ne!(outer, next);
            let mut journal = core::mem::take(&mut s.scratch.journal);
            journal.replay(mark.records, &mut s).unwrap();
            s.scratch.journal = journal;
            s.scratch.reset(mark);
            assert_eq!(s.demand.source_of(a), Some(DemandValue::Int(1)));
            assert!(s.arena.contains(outer));
            assert!(!s.arena.contains(next));
        }
        let mut journal = core::mem::take(&mut s.scratch.journal);
        journal.replay(0, &mut s).unwrap();
        assert_eq!(s.demand.source_of(a), Some(DemandValue::Int(0)));
        assert!(!s.arena.contains(outer));
    }
    #[test]
    fn second_merge_refusal_preserves_suffix_phase_and_revision() {
        let mut s = CoreSession::new(1);
        let a = s.source(DemandValue::Int(0)).unwrap();
        let b = s.source(DemandValue::Bool(false)).unwrap();
        s.turn(|t| {
            t.write_cell(a, DemandValue::Int(1))?;
            let s = &mut t.session;
            let old = s.evaluation.revision;
            s.evaluation.overlay.0.push((b, DemandValue::Int(2)));
            assert_eq!(s.merge_overlay(), Err(CoreFault::TypeMismatch));
            assert_eq!(s.evaluation.phase, TurnPhase::ActionSnapshot);
            assert_eq!(s.evaluation.revision, old);
            assert_eq!(s.evaluation.overlay.0, [(b, DemandValue::Int(2))]);
            s.evaluation.overlay.0[0].1 = DemandValue::Bool(true);
            s.merge_overlay()?;
            assert_eq!(s.check_write(a, DemandValue::Int(0))?, DemandValue::Int(1));
            Err::<(), _>(CoreFault::DivByZero)
        })
        .unwrap_err();
        assert_eq!(s.committed(a).unwrap().value, DemandValue::Int(0));
        assert_eq!(s.committed(b).unwrap().value, DemandValue::Bool(false));
    }
}
