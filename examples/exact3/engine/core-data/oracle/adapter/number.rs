
#[cfg(not(exact_core_no_std))]
impl Directory {
    fn number(&mut self,ticket:u64)->u64 {
        let n=self.0.get_mut().number_ticket(0,ticket).unwrap();
        assert_ne!(n,u32::MAX);
        n.into()
    }

    fn into_pairs(mut self)->BTreeMap<u64,u64> {
        let s=self.0.get_mut();
        let n=s.numbering_len(0).unwrap() as usize;
        let mut keys=vec![0;n];
        let mut ids=vec![0;n];
        assert!(s.ticket_pairs(0,&mut keys,&mut ids).unwrap());
        keys.into_iter().zip(ids.into_iter().map(u64::from)).collect()
    }
}
