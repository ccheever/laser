// One foreign loan per input. K owns the route log and live ranges.
pub(crate) struct RowLoans<'a> {
    input: Vec<LookRow<'a>>,
    routes: Vec<u64>,
    cursor: k::RcLoanCursor,
}

impl<'a> Rows<'a> {
    pub fn new() -> RowLoans<'a> {
        RowLoans {input:Vec::new(),routes:Vec::new(),cursor:Default::default()}
    }
}

impl<'a> RowLoans<'a> {
    pub fn push(&mut self, producer_of: &KeyMap<u64, u32>, row: LookRow<'a>) {
        let p = producer_of.get(row.key().1).copied();
        let extent=k::rc_row_extent(p.is_some(),p.unwrap_or_default(),self.cursor.buckets).unwrap();
        self.routes.resize(self.cursor.used as usize+1,0);
        assert!(k::rc_loan_push(&mut self.cursor,&mut self.routes,extent,p.unwrap_or_default()).unwrap());
        self.input.push(row);
    }

    pub fn finish(self) -> Rows<'a> {
        let mut spans=vec![k::RcSpan::default();self.cursor.buckets.try_into().unwrap()];
        let mut order=vec![0;self.cursor.used as usize];
        let split=u32::try_from(k::rc_rows_push(&self.routes,&mut spans,&mut order).unwrap()).unwrap();
        let read=|&i: &u32| self.input[i as usize];
        let (mapped,rest)=order.split_at(split as usize);
        let by=mapped.iter().map(read).collect();
        let placed=rest.iter().map(read).map(|r|r.key().0.clone()).collect();
        Rows {by,placed,spans}
    }
}
