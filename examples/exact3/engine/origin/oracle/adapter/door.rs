struct Door {
    epoch: ReplyEpoch,
    log: Vec<u64>,
}

impl Door {
    fn reserve(&mut self, kind: u32, op: Option<OperationId>, read: u64) -> Ticket {
        let (epoch,counter)=op.map_or((0,0),|op|(op.epoch,op.counter));
        loop {
            let ticket=k::eo_mint(&mut self.log,kind,epoch,counter,read).unwrap();
            if ticket!=0 { return ticket }
            let n=self.log.len().checked_mul(2).unwrap().max(6);
            self.log.resize(n,0);
        }
    }

    fn verdict(code:u32) -> Verdict {
        match code {
            1=>Verdict::UnknownCapability, 2=>Verdict::OwnerGone,
            3=>Verdict::Consumed, 4=>Verdict::ReplyRefused, 5=>Verdict::Cancelled,
            _=>unreachable!("door status {code}"),
        }
    }
}
