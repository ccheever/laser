        #[cfg(test)]
        let (workers,seed)=(work.replay_workers.unwrap_or(WORKERS),work.seed_replay_scans);
        #[cfg(not(test))]
        let (workers,seed)=(WORKERS,false);
        let mut p=Packet::pack(&self.jobs,&self.seconds,early);
        p.seconds.push(self.compile.to_bits());
        let n=self.jobs.len();
        let mut report=[0;5];
        let mut checked=true;
        let mut charged=0;
        let code=loop {
        let code=super::abi::lo_replay_ceiling(&p.words,&p.names,p.text.as_bytes(),&p.offsets,
            &p.edges,&mut p.seconds,&p.early,index(workers),seed && cfg!(debug_assertions),
            checked,limit as u64,&mut vec![0;n],&mut vec![0;n],
            &mut vec![0;n],&mut vec![0;n],&mut vec![0;n*3],&mut report).unwrap();
        work.add(|c|c.replay_admission_visits+=report[0]-charged);
        if code!=5 || !checked {break code;}
        charged=report[0];
        slot_overflow();
        checked=false;
        };
        if code==0 {return None;}
        assert!(code<=3);
        Some(reason(section,report[1]!=0,code,report[2],report[3],report[4]))
    }
}
