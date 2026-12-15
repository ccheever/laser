        use snapshot_abi::harness::{ce_snapshot_begin_turn,ce_snapshot_finish_turn};
        let mut turn=[0;5];
        let mut writes=Vec::new();
        let mut payload=Some(PAYLOAD);
        let mut verdict=Verdict::Accepted;
        let mut status=ce_snapshot_begin_turn(&mut turn,METHOD,self.session.is_some(),false).unwrap();
        while status==3 {
            let [serial,op,_,_,_]=turn;
            match op {
                ACTION=>verdict=INVOKE,
                10=>self.record(Cause::Open(self.url.clone()),verdict,std::mem::take(&mut writes)),
                11=>self.record(Cause::Event(Event::Back),verdict,std::mem::take(&mut writes)),
                _=>unreachable!()
            }
            status=ce_snapshot_finish_turn(&mut turn,serial,op,u32::from(verdict!=Verdict::Accepted),false,false,false).unwrap();
        }
        assert_eq!(status,0);
        verdict
