        let ring=&*self.0;
        let taken=ring.taken.load(Ordering::Relaxed) as u64;
        let sent=ring.sent.load(Ordering::Acquire) as u64;
        let waits=ring.is(Seed::Waits);
        let mut p=crate::k::NsPublish::default();
        let mut value=None;
        let mut spins=0;
        loop {
            let previous=p.step;
            let op=crate::k::ns_receive(&mut p,taken,sent,ring.slots.len() as u32,waits,value.is_some(),spins).unwrap();
            match op {
                1=>{
                    if previous==2{std::hint::spin_loop();}
                    value=ring.slots[p.slot as usize].try_lock().ok().and_then(|mut slot|slot.take());
                }
                2=>spins=ring.spins.fetch_add(1,Ordering::Relaxed),
                3=>{
                    ring.taken.store(p.cursor as usize+1,Ordering::Release);
                    return value
                }
                4=>return None,
                _=>unreachable!()
            }
        }
