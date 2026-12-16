// Lifetime-bearing values are call arguments, indexed by loan position.
// Only renderer::world consumes the result as vectors for sorting and dedup.
pub(crate) struct RowLoans<'a> {
    input: Vec<LookRow<'a>>,
    routes: Vec<u64>,
    spans: Vec<k::RcSpan>,
}

impl<'a> Rows<'a> {
    pub fn new() -> RowLoans<'a> {
        RowLoans {input: Vec::new(), routes: Vec::new(), spans: Vec::new()}
    }
}

impl<'a> RowLoans<'a> {
    pub fn push(&mut self, producer_of: &KeyMap<u64, u32>, row: LookRow<'a>) {
        let p = producer_of.get(row.key().1).copied();
        let n = k::rc_row_extent(p.is_some(), p.unwrap_or_default(), self.spans.len() as u64).unwrap();
        if n != 0 {
            self.spans.resize(n.try_into().unwrap(), Default::default());
        }
        self.routes.push(p.map_or(1u64<<32, u64::from));
        self.input.push(row);
    }

    pub fn finish(mut self) -> Rows<'a> {
        let mut order=vec![0; self.input.len()];
        let split=u32::try_from(k::rc_rows_push(&self.routes, &mut self.spans, &mut order).unwrap()).unwrap();
        let read = |&i: &u32| self.input[i as usize];
        let by = self.spans.iter().map(|s| {
            order[s.first as usize..][..s.count as usize].iter().map(read).collect()
        }).collect();
        let placed = order[split as usize..].iter().map(read).map(|r|r.key().0.clone()).collect();
        Rows { by, placed }
    }
}
