"""Keep ArcSwap primitives and typed callbacks. K schedules every attempt."""
def patch(data, replace):
    data=replace(data,'        self.activity_waking\n','    pub(super) fn begin_frame_help', '''        let waking=self.activity_waking.load_full();
        let helping=waking.as_ref().is_some_and(|p|p.frame_helping.load(Ordering::Acquire));
        match ash::ash_pending_source(waking.is_some(),helping).unwrap() {
            1=>waking,
            2=>self.activity_offer.load_full(),
            _=>unreachable!()
        }
    }

''')
    data=replace(data,'        self.pending_activity()\n','    // Only the Activity', '''        let p=self.pending_activity();
        ash::ash_needs_help(p.is_some(),p.as_ref().and_then(|p|p.receipt(state)).is_some()).unwrap()
    }

''')
    data=replace(data,'            if let Some(receipt) = pending.receipt(&current) {','            let receipt = Arc::new', '''            let receipt=pending.receipt(&current);
            let active=self.pending_activity();
            match ash::ash_help(receipt.is_some(),active.as_ref().is_some_and(|v|Arc::ptr_eq(v,pending))).unwrap() {
                0=>return None,
                1=>return receipt.cloned(),
                2=>{},
                _=>unreachable!()
            }
            let mut next=(**current).clone();
            let reply=(pending.apply)(self,&mut next);
            let (result,wake)=match (ash::ash_candidate(true,reply.is_continue()).unwrap(),reply) {
                (4,Continue(pair))=>pair,
                (3,Break(result))=>{next=(**current).clone(); (result,false)},
                _=>unreachable!()
            };
''')
    data=replace(data,'            if self.exchange(&current, next) {','    pub(super) fn update<T>', '''            match ash::ash_exchange(true,self.exchange(&current,next),wake).unwrap() {
                0=>continue,
                2=>return Some(receipt),
                3=>{self.signal();return Some(receipt)},
                _=>unreachable!()
            }
        }
    }

''')
    data=replace(data,'            if let Some(pending) = self.pending_activity()', '    pub(super) fn activity_update<T:', '''            let p=self.pending_activity();
            if ash::ash_needs_help(p.is_some(),p.as_ref().and_then(|p|p.receipt(&current)).is_some()).unwrap() {
                self.finish_activity(&p.unwrap());
            } else {
                let mut next=(**current).clone();
                let reply=change(&mut next);
                let changed=reply.is_continue();
                let (stable,value)=match (ash::ash_candidate(false,changed).unwrap(),reply) {
                    (1,Break(value))=>(Arc::ptr_eq(&self.state.load(),&current),value),
                    (2,Continue(value))=>{before_exchange();(self.exchange(&current,next),value)},
                    _=>unreachable!()
                };
                if ash::ash_exchange(changed,stable,false).unwrap()!=0 {return value}
            }
            current=self.state.load();
        }
    }

''')
    data=replace(data,'        for _ in 0..attempts {','        let pending = Arc::new', '''        let mut tried=0;
        loop {
            tried=ash::ash_retry(tried,attempts as u64).unwrap();
            if tried==0 {break}
            let current=self.state.load();
            let mut next=(**current).clone();
            let reply=change(self,&mut next);
            let changed=reply.is_continue();
            let (stable,value,wake)=match (ash::ash_candidate(false,changed).unwrap(),reply) {
                (1,Break(value))=>(Arc::ptr_eq(&self.state.load(),&current),value,false),
                (2,Continue((value,wake)))=>{before_exchange();(self.exchange(&current,next),value,wake)},
                _=>unreachable!()
            };
            match ash::ash_exchange(changed,stable,wake).unwrap() {
                0=>continue,
                1|2=>return value,
                3=>{self.signal();return value},
                _=>unreachable!()
            }
        }
''')
    data=replace(data,'        // An already awake frame', '    pub(super) fn has_offered_activity', """        assert_eq!(ash::ash_begin_help(0,false).unwrap(),1);
        let waking=self.activity_waking.load();
        if ash::ash_begin_help(1,waking.is_some()).unwrap()==2 {
            waking.as_ref().unwrap().frame_helping.store(true,Ordering::Release);
        }
    }

""")
    return data[:data.index('        // An early consumer')]+'''        let mut notify=Some(published);
        let mut receipt=None;
        for step in 0.. {
            match ash::ash_offer(step).unwrap() {
                1=>self.activity_waking.store(Some(pending.clone())),
                2=>self.signal(),
                3=>self.activity_offer.store(Some(pending.clone())),
                4=>notify.take().unwrap()(),
                5=>self.activity_waking.store(None),
                6=>receipt=self.finish_activity(&pending),
                7=>self.activity_offer.store(None),
                0=>break,
                _=>unreachable!()
            }
        }
        receipt.unwrap().result.downcast_ref::<T>().unwrap().clone()
    }
}
'''
