// Only the scene owner constructs Rows<Entry>. The route owner lends
// initialized visit rows and the tab-order UTF-8 loan through publication.
#[derive(Default)]
pub(super) struct Entries {
    pub rows: VisitRows,
    state: [u64; 7],
}

#[derive(Default, Debug)]
pub(super) struct VisitRows {
    visits: Vec<k::CeRoutesVisit>,
    urls: Vec<k::CeSpan>,
    text: String,
    spans: Vec<k::CeSpan>,
}

impl VisitRows {
    pub fn len(&self) -> usize {
        self.visits.len()
    }
    pub fn is_empty(&self) -> bool {
        self.visits.is_empty()
    }

    fn at(&self, visit: u64) -> Option<usize> {
        (k::ce_routes_visit_at(&self.visits, visit).unwrap() as usize).checked_sub(1)
    }
    pub fn get(&self, visit: &u64) -> Option<(Entry, &str)> {
        self.at(*visit).map(|i| self.entry(i))
    }
    #[cfg(exact_native)]
    pub fn contains(&self, visit: &u64) -> bool {
        self.at(*visit).is_some_and(|i| self.visits[i].pushed != 0)
    }
    fn entry(&self, i: usize) -> (Entry, &str) {
        let v = self.visits[i];
        let span = self.spans[i];
        #[allow(unused_mut)]
        let mut row = Entry::new(
            v.id,
            0,
            0,
            v.order,
            v.presentation,
            v.route,
            v.group,
            v.column,
        );
        #[cfg(exact_native)]
        {
            row.presented_stack = v.stack;
        }
        (
            row,
            &self.text[span.first as usize..(span.first + span.count) as usize],
        )
    }
    // Convert directly into the scene's required wire type. Nothing
    // here survives as a second route index.
    pub fn scene_rows(&self) -> Rows<Entry> {
        self.visits
            .iter()
            .enumerate()
            .map(|(i, v)| {
                let (entry, url) = self.entry(i);
                (v.id, (entry, String::from(url)))
            })
            .collect()
    }
    pub fn iter(&self) -> impl Iterator<Item = (&u64, (Entry, &str))> {
        self.visits
            .iter()
            .enumerate()
            .map(|(i, v)| (&v.id, self.entry(i)))
    }
    pub fn pushed_ids(&self) -> impl Iterator<Item = u64> + '_ {
        self.visits.iter().filter(|v| v.pushed != 0).map(|v| v.id)
    }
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
            &mut self.rows.visits,
            &mut self.state,
        )
        .unwrap();
        at != 0
    }
}
