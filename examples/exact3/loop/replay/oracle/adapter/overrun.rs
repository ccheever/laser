        #[cfg(test)]
        let (workers,seed)=(work.replay_workers.unwrap_or(WORKERS),work.seed_replay_scans);
        #[cfg(not(test))]
        let (workers,seed)=(WORKERS,false);
        let mut p=Packet::pack(&self.jobs,&self.seconds,early);
        p.seconds.push(self.compile.to_bits());
        let n=self.jobs.len();
        let mut report=[0;5];
        let code=super::abi::lo_replay_ceiling(&p.words,&p.names,p.text.as_bytes(),&p.offsets,
            &p.edges,&mut p.seconds,&p.early,index(workers),seed && cfg!(debug_assertions),
            cfg!(debug_assertions),limit as u64,&mut vec![0;n],&mut vec![0;n],
            &mut vec![0;n],&mut vec![0;n],&mut vec![0;n*3],&mut report).unwrap();
        work.add(|c|c.replay_admission_visits+=report[0]);
        if code==0 {return None;}
        assert!(code<=3);
        Some(reason(section,report[1]!=0,code,report[2],report[3],report[4]))
    }
}
