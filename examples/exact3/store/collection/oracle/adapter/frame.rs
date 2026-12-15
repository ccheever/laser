impl RecordLoan {
    pub(crate) fn ticket(ticket: &exact_collection_api::Ticket) -> Self {
        use exact_collection_api::Cut;
        let mut loan = Self::default();
        loan.meta.extend([
            ticket.grant,
            ticket.source.into(),
            ticket.collection.into(),
            ticket.captured_seq,
        ]);
        loan.values(&ticket.span.prefix);
        for cut in [&ticket.span.lo, &ticket.span.hi] {
            match cut {
                Cut::Low => loan.meta.push(0),
                Cut::High => loan.meta.push(3),
                Cut::Before(p) | Cut::After(p) => {
                    loan.meta
                        .push(if matches!(cut, Cut::Before(_)) { 1 } else { 2 });
                    loan.values(&p.order);
                    loan.values(&p.key);
                }
            }
        }
        loan
    }
    pub(crate) fn located(v: &exact_collection_api::Located) -> Self {
        let mut loan = Self::default();
        loan.load_location(v);
        loan
    }
    pub(crate) fn load_location(&mut self, v: &exact_collection_api::Located) {
        let loan = self;
        loan.meta.clear();
        loan.bytes.clear();
        loan.meta.push(v.identity.collection.into());
        loan.values(&v.identity.key);
        loan.values(&v.position.order);
        loan.values(&v.position.key);
    }
}
