//! Typed scalar cells and their ordered, phase-local verification (LLP 1190 C2).
//! Adapter over the K port in examples/exact3/engine/core/demand/: K owns every cell's
//! state and bookkeeping, the turn's candidates, `pull`, the live walk, settlement,
//! reconciliation and commit. The adapter holds the K tables, journals the states K
//! logs on first touch, and keeps the session's staging of mounted text.
mod edges;
mod phases;

use crate::journal::{DedupStamp, Revision, TouchStamp, TxnJournal};
use crate::{CoreFault, SlotId};
use alloc::vec::Vec;
pub use phases::ViewQuery;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CellId(pub usize);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DemandValue {
    Int(i64),
    Bool(bool),
}
impl DemandValue {
    fn words(self) -> (u64, u64) {
        match self {
            Self::Int(v) => (1, v as u64),
            Self::Bool(b) => (2, b as u64),
        }
    }
    fn from_words(tag: u64, value: u64) -> Option<Self> {
        match tag {
            1 => Some(Self::Int(value as i64)),
            2 => Some(Self::Bool(value != 0)),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub enum Expr {
    Read(CellId),
    Add(CellId, CellId),
    Divide(CellId, CellId),
    Equal(CellId, CellId),
    If {
        guard: CellId,
        yes: CellId,
        no: CellId,
    },
    And(CellId, CellId),
    Or(CellId, CellId),
    /// The index selects a cell from a contiguous plan-declared range.
    Index {
        index: CellId,
        first: CellId,
        len: usize,
    },
}
impl Expr {
    fn words(self) -> [u64; 4] {
        let w = |c: CellId| c.0 as u64;
        match self {
            Self::Read(a) => [1, w(a), 0, 0],
            Self::Add(a, b) => [2, w(a), w(b), 0],
            Self::Divide(a, b) => [3, w(a), w(b), 0],
            Self::Equal(a, b) => [4, w(a), w(b), 0],
            Self::If { guard, yes, no } => [5, w(guard), w(yes), w(no)],
            Self::And(a, b) => [6, w(a), w(b), 0],
            Self::Or(a, b) => [7, w(a), w(b), 0],
            Self::Index { index, first, len } => [8, w(index), w(first), len as u64],
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RootKind {
    Action,
    Settlement,
    MountedBinding,
    IntoView,
    LayoutConstraint,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TurnPhase {
    #[default]
    ActionSnapshot,
    IntoView,
    FinalSettle,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sample {
    pub value: DemandValue,
    pub changed_at: Revision,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DemandCounters {
    pub bodies_executed: u64,
    pub dormant_bodies_executed: u64,
    pub frontier_marks: u64,
    pub early_cutoffs: u64,
    pub guard_rechecks: u64,
    pub retired_edges: u64,
    pub notifications: u64,
}

/// A cell's journaled state: the first 26 words of its K row.
#[derive(Clone, Copy, Default)]
pub(crate) struct CellState(pub(crate) [u64; STATE]);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DemandChange {
    pub cell: CellId,
    pub kind: RootKind,
    pub count: u32,
    pub sample: Sample,
}

const STATE: usize = 26;
const ROW: usize = 44;
const HEAD: usize = 16;
const LOG: usize = 29;
// Turn header words of demand/graph.lsrk.
const T_PHASE: usize = 0;
const T_REV: usize = 1;
const T_STAMP: usize = 3;
const T_NCAND: usize = 4;
const T_NCHG: usize = 7;
const T_NLOG: usize = 8;
const T_JTURN: usize = 9;
const T_JWM: usize = 10;
const T_NOUT: usize = 11;

pub(crate) fn fault(code: u32) -> CoreFault {
    use CoreFault::*;
    match code {
        1 => DivByZero,
        2 => CycleDetected,
        3 => InvalidPhase,
        4 => StepBudgetExceeded,
        5 => DepthBudgetExceeded,
        6 => InvalidOpcode,
        7 => UnsupportedOpcode,
        8 => TypeMismatch,
        9 => StackUnderflow,
        10 => OutOfBounds,
        11 => AllocationRefused,
        12 => ResourceExhausted,
        14 => MalformedRecord,
        15 => MalformedStyle,
        16 => IntegerOverflow,
        17 => StaleSlot,
        18 => StaleBase,
        19 => BudgetExceeded,
        20 => StaleScope,
        _ => InvalidPlan,
    }
}
fn check(code: u32) -> Result<(), CoreFault> {
    if code == 0 {
        Ok(())
    } else {
        Err(fault(code))
    }
}
fn kind_of(k: u64) -> RootKind {
    [
        RootKind::Action,
        RootKind::Settlement,
        RootKind::MountedBinding,
        RootKind::IntoView,
        RootKind::LayoutConstraint,
    ][k as usize]
}
fn zeroed(n: usize) -> Result<Vec<u64>, CoreFault> {
    let mut v = Vec::new();
    v.try_reserve_exact(n)?;
    v.resize(n, 0);
    Ok(v)
}

/// The K graph table and work area, the output node of each binding, and the
/// committed settlement's changes.
#[derive(Default)]
pub(crate) struct DemandGraph {
    g: Vec<u64>,
    w: Vec<u64>,
    outputs: Vec<Option<SlotId>>,
    changes: Vec<DemandChange>,
}

impl DemandGraph {
    fn len(&self) -> usize {
        self.g.first().map_or(0, |&n| n as usize)
    }
    fn cap(&self) -> u64 {
        self.g.get(1).copied().unwrap_or(0)
    }
    fn grow(&mut self) -> Result<(), CoreFault> {
        if self.g.is_empty() {
            let mut g = zeroed(HEAD)?;
            g[1] = 0;
            let w = zeroed(core_k::core_demand_work_words(0).unwrap() as usize)?;
            self.g = g;
            self.w = w;
        }
        // Double as Vec does, up to the most cells K can address.
        let cap = (self.cap() * 2).max(4).min(core_k::core_demand_max_cap().unwrap());
        if cap <= self.cap() {
            return Err(CoreFault::AllocationRefused);
        }
        let words = core_k::core_demand_graph_words(cap).unwrap();
        let work = core_k::core_demand_work_words(cap).unwrap();
        if words == 0 || work == 0 {
            return Err(CoreFault::AllocationRefused);
        }
        let mut g = zeroed(words as usize)?;
        let mut w = zeroed(work as usize)?;
        check(core_k::core_demand_grow(&self.g, &self.w, &mut g, &mut w, cap).unwrap())?;
        self.g = g;
        self.w = w;
        Ok(())
    }
    fn define(
        &mut self,
        expr: Option<Expr>,
        source: Option<Sample>,
        output: Option<SlotId>,
    ) -> Result<CellId, CoreFault> {
        if self.len() as u64 >= self.cap() {
            self.grow()?;
        }
        self.outputs.try_reserve(1)?;
        let [op, a, b, c] = expr.map_or([0; 4], Expr::words);
        let (tag, value, at) = source.map_or((0, 0, 0), |s| {
            let (tag, value) = s.value.words();
            (tag, value, s.changed_at.0)
        });
        let id = core_k::core_demand_define(&mut self.g, op, a, b, c, output.is_some(), tag, value, at).unwrap();
        if id >> 32 != 0 {
            return Err(fault(id as u32));
        }
        self.outputs.push(output);
        Ok(CellId(id as usize))
    }
    fn exists(&self, id: CellId) -> Result<(), CoreFault> {
        (id.0 < self.len()).then_some(()).ok_or(CoreFault::OutOfBounds)
    }
    fn row(&self, id: CellId) -> Option<[u64; ROW]> {
        let mut row = [0u64; ROW];
        (id.0 < self.len() && core_k::core_demand_row(&self.g, id.0 as u64, &mut row).unwrap() == 0)
            .then_some(row)
    }
    fn output(&self, id: CellId) -> Result<Option<SlotId>, CoreFault> {
        self.outputs.get(id.0).copied().ok_or(CoreFault::OutOfBounds)
    }
    /// A root count outside a turn's scope, or inside one with its header.
    fn roots(&self, t: &[u64; 16], id: CellId, kind: RootKind) -> u32 {
        let mut out = [0u64; 7];
        if id.0 >= self.len() {
            return 0;
        }
        match core_k::core_demand_read(&self.g, t, &self.w, id.0 as u64, 2, kind as u32, &mut out).unwrap() {
            0 => out[0] as u32,
            _ => 0,
        }
    }

    pub(crate) fn restore(
        &mut self,
        id: CellId,
        state: CellState,
        previous: TouchStamp,
    ) -> Result<(), CoreFault> {
        let [turn, watermark] = previous.k_words();
        check(core_k::core_demand_restore(&mut self.g, id.0 as u64, &state.0, turn, watermark).unwrap())
    }

    /// Hand the states K logged on first touch to the journal. Where the journal
    /// refuses one, the cells not yet journaled take back their logged state, so
    /// the turn's replay restores exactly the journaled ones.
    fn forward(&mut self, t: &mut [u64; 16], journal: &mut TxnJournal) -> Result<(), CoreFault> {
        let n = core::mem::take(&mut t[T_NLOG]) as usize;
        let base = self.log_base();
        for k in 0..n {
            let at = base + k * LOG;
            let mut state = CellState::default();
            state.0.copy_from_slice(&self.w[at + 3..at + 3 + STATE]);
            let previous = TouchStamp::from_k(self.w[at + 1], self.w[at + 2]);
            if let Err(f) = journal.before_cell(CellId(self.w[at] as usize), state, previous) {
                for j in (k..n).rev() {
                    let at = base + j * LOG;
                    let mut image = [0u64; STATE];
                    image.copy_from_slice(&self.w[at + 3..at + 3 + STATE]);
                    let (turn, watermark) = (self.w[at + 1], self.w[at + 2]);
                    core_k::core_demand_restore(&mut self.g, self.w[at], &image, turn, watermark).unwrap();
                }
                return Err(f);
            }
        }
        Ok(())
    }
    fn log_base(&self) -> usize {
        core_k::core_demand_area(self.cap(), 2).unwrap() as usize
    }
    fn outputs_base(&self) -> usize {
        core_k::core_demand_area(self.cap(), 1).unwrap() as usize
    }
    fn changes_base(&self) -> usize {
        core_k::core_demand_area(self.cap(), 0).unwrap() as usize
    }
    /// One mutating K call under the journal's stamp, then its log.
    fn edit(
        &mut self,
        t: &mut [u64; 16],
        journal: &mut TxnJournal,
        call: impl FnOnce(&mut [u64], &mut [u64; 16], &mut [u64]) -> u32,
    ) -> Result<(), CoreFault> {
        if self.g.is_empty() {
            return Err(CoreFault::OutOfBounds);
        }
        let [turn, watermark] = journal.stamp().k_words();
        t[T_JTURN] = turn;
        t[T_JWM] = watermark;
        let code = call(&mut self.g, t, &mut self.w);
        self.forward(t, journal)?;
        check(code)
    }

    pub(super) fn root(
        &mut self,
        id: CellId,
        kind: RootKind,
        add: bool,
        journal: &mut TxnJournal,
    ) -> Result<(), CoreFault> {
        let mut t = [0u64; 16];
        self.edit(&mut t, journal, |g, t, w| {
            core_k::core_demand_root(g, t, w, id.0 as u64, kind as u64, add).unwrap()
        })
    }
    /// The candidate words of this turn's `i`th candidate, for the session's tests.
    #[cfg(test)]
    fn candidate(&mut self, i: usize) -> &mut [u64] {
        &mut self.w[i * 19..i * 19 + 19]
    }
    #[cfg(test)]
    fn source_of(&self, id: CellId) -> Option<DemandValue> {
        let row = self.row(id)?;
        DemandValue::from_words(row[0], row[1])
    }
}

#[derive(Default)]
struct WriteOverlay(Vec<(CellId, DemandValue)>);

#[derive(Default)]
pub(crate) struct DemandTurn {
    pub(crate) phase: TurnPhase,
    revision: Revision,
    stamp: DedupStamp,
    t: [u64; 16],
    overlay: WriteOverlay,
    scoped: Vec<(CellId, RootKind)>,
    new_roots: Vec<u64>,
    released: Vec<u64>,
    changes: Vec<DemandChange>,
}

impl DemandTurn {
    pub(crate) fn new(revision: Revision, stamp: DedupStamp) -> Self {
        let mut turn = Self {
            revision,
            stamp,
            ..Default::default()
        };
        turn.t[T_STAMP] = stamp.0;
        turn
    }
    /// The header K reads: the phase and revision the session last set.
    fn header(&mut self) -> &mut [u64; 16] {
        self.t[T_PHASE] = self.phase as u64;
        self.t[T_REV] = self.revision.0;
        self.t[T_STAMP] = self.stamp.0;
        &mut self.t
    }

    fn pull(
        &mut self,
        graph: &mut DemandGraph,
        id: CellId,
        _depth: usize,
        #[cfg(debug_assertions)] demanded: bool,
    ) -> Result<Sample, CoreFault> {
        #[cfg(not(debug_assertions))]
        let demanded = true;
        if graph.g.is_empty() {
            return Err(CoreFault::OutOfBounds);
        }
        let mut out = [0u64; 3];
        let t = self.header();
        check(core_k::core_demand_pull(&mut graph.g, t, &mut graph.w, id.0 as u64, demanded, &mut out).unwrap())?;
        let value = DemandValue::from_words(out[0], out[1]).ok_or(CoreFault::InvalidPlan)?;
        Ok(Sample {
            value,
            changed_at: Revision(out[2]),
        })
    }
}

#[cfg(test)]
use crate as engine;
#[cfg(test)]
#[path = "../tests/demand_phases/seeds.rs"]
mod seeds;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn failed_pull_is_retryable_with_the_original_cause() {
        let mut s = crate::CoreSession::new(1);
        let id = s.derive(Expr::Read(CellId(300))).unwrap();
        let mut turn = DemandTurn::new(Revision(1), DedupStamp(1));
        for _ in 0..2 {
            assert_eq!(
                turn.pull(
                    &mut s.demand,
                    id,
                    0,
                    #[cfg(debug_assertions)]
                    true
                ),
                Err(CoreFault::OutOfBounds)
            );
        }
    }

    #[test]
    fn observer_refuses_rewound_revision() {
        assert!(seeds::clock_history(|_, _| {}));
        assert!(!seeds::clock_history(|s, old| s
            .protocol
            .rewind_revision(old)));
    }

    #[test]
    fn observer_refuses_net_equal_stamp_inflation() {
        assert!(seeds::net_equal(|_, _| {}));
        assert!(!seeds::net_equal(|s, id| {
            let inflated = s.clocks().0;
            // The committed sample's change revision, word 4 of the cell's row.
            s.demand.g[HEAD + id.0 * ROW + 4] = inflated.0;
        }));
    }
}

pub mod bindings;
