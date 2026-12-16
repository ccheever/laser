        let ring=&*self.0;
        let sent=ring.sent.load(Ordering::Relaxed) as u64;
        let taken=ring.taken.load(Ordering::Acquire) as u64;
        let mut p=crate::k::NsPublish::default();
        let mut op=crate::k::ns_claim(&mut p,sent,taken,ring.slots.len() as u64,ring.is(Seed::Waits),
            ring.is(Seed::FreesClosing),Arc::strong_count(&self.0)==1).unwrap();
        let (mut value,mut during)=(Some(value),Some(during));
        loop {
            let mut written=false;
            match op {
                0=>return Err(value.take().unwrap()),
                1=>{
                    if let Ok(mut slot)=ring.slots[p.slot as usize].try_lock(){
                        *slot=value.take();
                        written=true;
                    }
                }
                2=>during.take().unwrap()(),
                3=>ring.sent.store(p.cursor as usize+1,Ordering::Release),
                4=>drop(value.take()),
                5=>return Ok(()),
                _=>unreachable!()
            }
            op=crate::k::ns_publish(&mut p,written).unwrap();
        }
