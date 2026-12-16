    fn retention(&self) -> (Vec<u32>,usize,Vec<u8>) {
        let kinds: Vec<_>=self.jobs.iter().zip(&self.targets).map(|(j,t)|
            if j.exclusive.iter().any(|r|r==EARLY_TARGET){3}else{t.is_some() as u8}).collect();
        let pools: Vec<_>=self.jobs.iter().map(|j|j.pools.early_target as u64).collect();
        let mut slots=[0];
        let mut ids=vec![0;kinds.len()];
        let n=super::abi::lo_replay_targets(&kinds,&pools,&mut ids,&mut slots).unwrap();
        assert_ne!(n,u32::MAX);
        ids.truncate(n as usize);
        (ids,slots[0] as usize,kinds)
    }

    pub(super) fn early_targets(&self)->Vec<String> {
        (0..self.retention().1).map(early_target).collect()
    }

    #[cfg(test)]
    pub(super) fn first_target(&self,i:usize)->Option<String>{
        match self.retention().2[i] {
            3=>Some(early_target(0)),
            _=>self.targets[i].clone(),
        }
    }

    pub(super) fn live_targets(&self)->Vec<String>{
        let (ids,n,_)=self.retention();
        ids.into_iter().map(|i|self.targets[i as usize].clone().unwrap())
            .chain((0..n).map(early_target)).collect()
    }
