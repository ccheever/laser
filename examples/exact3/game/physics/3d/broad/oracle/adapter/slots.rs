    pub(super) fn slot_snapshot(&self,limit:u32)->(Vec<u32>,usize) {
        let input:Vec<_>=self.slots.iter().map(|row| match row {
            Some(p)=>kp::P3DerivedSlot{occupied:1,proxy:k_proxy(p,p.bound)},
            None=>kp::P3DerivedSlot::default(),
        }).collect();
        let mut ids=vec![0;input.len()];
        let result=kp::p3_slot_scan(&input,input.len().try_into().unwrap(),limit,&mut ids).unwrap();
        assert_eq!(result.status,0);
        ids.truncate(result.count as usize);
        (ids,result.extent as usize)
    }
    pub fn ids(&self) -> impl Iterator<Item = u32> + '_ {
        self.slot_snapshot(u32::MAX).0.into_iter()
    }
