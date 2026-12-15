let txn=&self.state.txn;
let flags:u32=match txn.ending { Some(TxnEnd::Commit)=>1,Some(TxnEnd::Rollback(_))=>2,None=>0 }
    | ((txn.removing.is_some() as u32)<<2) | ((txn.validating as u32)<<3) | ((txn.active as u32)<<4)
    | ((self.state.current.is_some() as u32)<<5) | ((self.applying as u32)<<6) | ((!self.writes.is_empty() as u32)<<7);
