//! Each operand owns its link in the input's intrusive reader list. Adapter over the
//! K port: the lists, the live-path proof, the live walk and reconciliation are K
//! (examples/exact3/engine/core/demand/graph.lsrk and evaluate.lsrk).
use super::*;

#[derive(Clone, Copy)]
pub(super) struct Port {
    pub reader: CellId,
    pub index: usize,
}

impl DemandGraph {
    fn wire(&mut self, port: Port, input: u64, link: bool, journal: &mut TxnJournal) -> Result<(), CoreFault> {
        let mut t = [0u64; 16];
        self.edit(&mut t, journal, |g, t, w| {
            core_k::core_demand_wire(g, t, w, port.reader.0 as u64, port.index as u64, input, link).unwrap()
        })
    }
    pub(super) fn link(&mut self, port: Port, input: CellId, journal: &mut TxnJournal) -> Result<(), CoreFault> {
        self.wire(port, input.0 as u64, true, journal)
    }
    pub(super) fn unlink(&mut self, port: Port, journal: &mut TxnJournal) -> Result<CellId, CoreFault> {
        let row = self.row(port.reader).ok_or(CoreFault::OutOfBounds)?;
        let input = row.get(19 + port.index * 3).copied().unwrap_or(0);
        self.wire(port, 0, false, journal)?;
        Ok(CellId(input as usize - 1))
    }
}

impl DemandTurn {
    /// One live reader suffices. Prove a guarded path from its root inward
    /// before testing equality here, even when this cell has many readers.
    pub(super) fn live(&mut self, graph: &mut DemandGraph, id: CellId) -> Result<bool, CoreFault> {
        if graph.g.is_empty() {
            return Err(CoreFault::OutOfBounds);
        }
        let mut out = [0u64; 1];
        let t = self.header();
        check(core_k::core_demand_live(&mut graph.g, t, &mut graph.w, id.0 as u64, &mut out).unwrap())?;
        Ok(out[0] != 0)
    }

    /// Remove obsolete links before installing the final DAG, then retire what
    /// lost its last reader and what the turn released.
    pub(super) fn reconcile(
        &mut self,
        graph: &mut DemandGraph,
        journal: &mut TxnJournal,
    ) -> Result<(), CoreFault> {
        let released = core::mem::take(&mut self.released);
        let t = self.header();
        let result = graph.edit(t, journal, |g, t, w| {
            core_k::core_demand_reconcile(g, t, w, &released).unwrap()
        });
        self.released = released;
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn live_detects_reverse_cycles_and_can_retry_after_repair() {
        let mut s = crate::CoreSession::new(1);
        let a = s.derive(Expr::Read(CellId(1))).unwrap();
        let b = s.derive(Expr::Read(a)).unwrap();
        let mut turn = DemandTurn::new(Revision(1), DedupStamp(1));
        s.scratch.journal.begin(turn.stamp);
        for (reader, input) in [(a, b), (b, a)] {
            s.demand
                .link(Port { reader, index: 0 }, input, &mut s.scratch.journal)
                .unwrap();
        }
        assert_eq!(turn.live(&mut s.demand, a), Err(CoreFault::CycleDetected));
        s.demand
            .unlink(
                Port {
                    reader: b,
                    index: 0,
                },
                &mut s.scratch.journal,
            )
            .unwrap();
        assert_eq!(turn.live(&mut s.demand, a), Ok(false));
    }
}
