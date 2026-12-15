// Rows and pushed are immutable publication mirrors required by
// publication.rs. The group indexes and changes visits in K.
#[derive(Default)]
pub(super) struct Entries {
    pub rows: Rows<Entry>,
    #[cfg(exact_native)]
    pub pushed: alloc::collections::BTreeSet<u64>,
    visits: Vec<k::CeRoutesVisit>,
    state: [u64; 7],
}

#[derive(Clone, Copy)]
struct Inspector {
    visit: u64,
    detail: u64,
    slot: exact_core::SlotId,
}

impl Entries {
    fn inspector(&self) -> Option<Inspector> {
        let [_, _, detail, visit, held, slot, generation] = self.state;
        (held != 0).then_some(Inspector {
            detail,
            visit,
            slot: exact_core::SlotId {
                slot: slot as _,
                generation: generation as _,
            },
        })
    }
    fn place(
        &mut self,
        op: u32,
        report: Inspector,
        node: u32,
        shown: Option<u32>,
        attach: bool,
    ) -> bool {
        let at = k::ce_routes_inspector(
            op,
            report.visit,
            report.detail,
            node,
            shown.unwrap_or_default(),
            shown.is_some(),
            attach,
            report.slot.slot,
            report.slot.generation,
            &mut self.visits,
            &mut self.state,
        )
        .unwrap();
        if at == 0 {
            return false;
        }
        let row = self.visits[at as usize - 1];
        let mirror = &mut self.rows.get_mut(&row.id).unwrap().0;
        mirror.column = row.column;
        mirror.modal_group = row.group;
        true
    }
}
