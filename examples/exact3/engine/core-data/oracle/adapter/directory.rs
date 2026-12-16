
// The two wire segments hold every field of the issued identity and
// the destination. Only the original Turn can issue or retire an identity.
struct Directory(core::cell::RefCell<k::directory::host::Session>);

impl Default for Directory {
    fn default() -> Self {
        Self::try_new().unwrap()
    }
}

impl Directory {
    fn try_new() -> Result<Self,CoreFault> {
        let mut s=k::directory::host::Session::new(1).map_err(|_|CoreFault::AllocationRefused)?;
        s.create(0).map_err(|_|CoreFault::AllocationRefused)?;
        Ok(Self(s.into()))
    }

    fn from_plan(plan: &Plan, sends: bool) -> Result<Self,String> {
        let names: Vec<_> = plan.sources.iter().map(|s|s.name.0).collect();
        let fetches: Vec<_> = plan.fetches.iter().map(|f|f.source.0).collect();
        let slots: Vec<_> = plan.mutations.iter().map(|m|m.slot.0).collect();
        let mut dir = Self::try_new().map_err(|_|"cannot allocate source directory")?;
        if !dir.0.get_mut().bind_plan(0,&names,&fetches,&slots,sends).map_err(|_|"cannot index source declarations")? {
            return Err("cannot index source declarations".into());
        }
        Ok(dir)
    }

    fn signature(&self, name: u32) -> Option<usize> {
        let i=self.0.borrow_mut().signature(0,name).unwrap();
        (i!=u32::MAX).then_some(i as usize)
    }

    fn fetch(&self, name: u32) -> Option<usize> {
        let i=self.0.borrow_mut().fetch_row(0,name).unwrap();
        (i!=u32::MAX).then_some(i as usize)
    }

    fn assignments(&self, writes: &[(exact_plan::SlotsId,Value)]) -> Vec<u32> {
        let keys: Vec<_> = writes.iter().map(|(k,_)|k.0).collect();
        let mut ids=vec![0;keys.len()];
        let n=self.0.borrow_mut().assignments(0,&keys,&mut ids).unwrap();
        assert!(n as usize<=ids.len());
        ids.truncate(n as usize);
        ids
    }

    fn try_reserve(&mut self, n: usize) -> Result<(),CoreFault> {
        if self.0.get_mut().reserve_live(0,n as u64).map_err(|_|CoreFault::AllocationRefused)? {
            Ok(())
        } else {
            Err(CoreFault::AllocationRefused)
        }
    }

    fn identity(cap: Capability) -> [u64;11] {
        use exact_core::door::{CapabilityClass, OwnerKind, ScopeId};
        let r=cap.record;
        let (scope,a,b)=match r.scope_id {
            ScopeId::UiGeneration(generation)=>(0,generation,0),
            ScopeId::Durable{session_lineage,op_id}=>(1,session_lineage,op_id),
        };
        let class=match r.class {
            CapabilityClass::Timer=>0, CapabilityClass::Resource=>1, CapabilityClass::Subscription=>2,
        };
        [cap.ticket,r.session_id,r.ticket_slot.into(),r.ticket_gen.into(),
         u64::from(r.owner_kind==OwnerKind::Durable),scope,a,b,class,
         u64::from(r.expected_seq.is_some()),r.expected_seq.unwrap_or(0)]
    }

    fn insert(&mut self, ticket: u64, (cap,target): (Capability,Target)) {
        assert_eq!(ticket,cap.ticket);
        let mut w=[0;16];
        w[..11].copy_from_slice(&Self::identity(cap));
        w[11..].copy_from_slice(&match target {
            Target::Resource(i)=>[0,i as u64,0,0,0],
            Target::Member{family,id}=>[1,family as u64,id as u64,0,0],
            Target::Mutation{index,source,fetch}=>[2,index as u64,source.0.into(),
                u64::from(fetch.is_some()),fetch.unwrap_or(0) as u64],
        });
        assert!(self.0.get_mut().put_live(0,&w).unwrap());
    }

    fn destination(w: &[u64;16]) -> Target {
        let index=w[12] as usize;
        match w[11] {
            0=>Target::Resource(index),
            1=>Target::Member{family:index,id:w[13] as usize},
            2=>Target::Mutation{index,source:exact_plan::StrId(w[13] as u32),
                fetch:(w[14]!=0).then_some(w[15] as usize)},
            _=>unreachable!(),
        }
    }

    fn target(&self, cap: Capability) -> Option<Target> {
        let mut w=[0;16];
        self.0.borrow_mut().get_live(0,&Self::identity(cap),&mut w).unwrap()
            .then(||Self::destination(&w))
    }

    fn remove(&mut self, ticket: &u64) -> Option<Target> {
        let mut w=[0;16];
        self.0.get_mut().take_live(0,*ticket,&mut w).unwrap().then(||Self::destination(&w))
    }

    fn ids(&self) -> Vec<u64> {
        let mut s=self.0.borrow_mut();
        let mut keys=vec![0;s.live_len(0).unwrap() as usize];
        assert!(s.live_ids(0,&mut keys).unwrap());
        keys
    }
}

#[cfg(debug_assertions)]
impl core::fmt::Debug for Directory {
    fn fmt(&self, fmt:&mut core::fmt::Formatter<'_>)->core::fmt::Result {
        use exact_core::door::{CapabilityClass, OwnerKind, ScopeId};
        let mut s=self.0.borrow_mut();
        let mut map=fmt.debug_map();
        for i in 0..s.live_len(0).unwrap() {
            let mut w=[0;16];
            assert!(s.live_at(0,i,&mut w).unwrap());
            let record=CapabilityRecord {
                session_id:w[1],ticket_slot:w[2] as u32,ticket_gen:w[3] as u32,
                owner_kind:if w[4]==0 {OwnerKind::Ui} else {OwnerKind::Durable},
                scope_id:if w[5]==0 {ScopeId::UiGeneration(w[6])}
                    else {ScopeId::Durable{session_lineage:w[6],op_id:w[7]}},
                class:match w[8] {0=>CapabilityClass::Timer,1=>CapabilityClass::Resource,
                    2=>CapabilityClass::Subscription,_=>unreachable!()},
                expected_seq:(w[9]!=0).then_some(w[10]),
            };
            map.entry(&w[0],&(Capability{ticket:w[0],record},Self::destination(&w)));
        }
        map.finish()
    }
}
