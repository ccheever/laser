struct Door {
    epoch: ReplyEpoch,
    book: k::EoDoor,
    log: Vec<Vec<k::EoIssued>>,
}

impl Door {
    fn reserve(&mut self, kind: u32, op: Option<OperationId>, read: u64) -> Ticket {
        let (epoch,counter)=op.map_or((0,0),|op|(op.epoch,op.counter));
        let page=k::eo_reservation(self.book).unwrap() as usize;
        if page==self.log.len() {
            self.log.push(vec![Default::default();k::eo_ticket_capacity().unwrap() as usize]);
        }
        let ticket=k::eo_mint(&mut self.book,&mut self.log[page],page as u64,kind,epoch,counter,read).unwrap();
        assert_ne!(ticket,0);
        ticket
    }

    fn page(&self,ticket:Ticket)->&[k::EoIssued] {
        let page=k::eo_ticket_page(ticket).unwrap();
        self.log.get(page as usize).map_or(&[],Vec::as_slice)
    }

    fn verdict(code:u32) -> Verdict {
        match code {
            1=>Verdict::UnknownCapability, 2=>Verdict::OwnerGone,
            3=>Verdict::Consumed, 4=>Verdict::ReplyRefused, 5=>Verdict::Cancelled,
            _=>unreachable!("door status {code}"),
        }
    }
}
