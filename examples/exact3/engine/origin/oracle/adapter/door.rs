struct Door {
    epoch: ReplyEpoch,
    log: Vec<Vec<u64>>,
}

impl Door {
    fn reserve(&mut self, kind: u32, op: Option<OperationId>, read: u64) -> Ticket {
        let (epoch,counter)=op.map_or((0,0),|op|(op.epoch,op.counter));
        loop {
            if self.log.is_empty() { self.log.push(vec![0;1+256*5]) }
            let last=self.log.len()-1;
            let local=k::eo_mint(&mut self.log[last],kind,epoch,counter,read).unwrap();
            if local!=0 {
                let ticket=k::eo_global(last as u64,local).unwrap();
                assert_ne!(ticket,0);
                return ticket
            }
            self.log.push(vec![0;1+256*5]);
        }
    }

    fn page(&self,ticket:Ticket)->&[u64] {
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
