"""Install host requests at precise boundaries in the disposable crate."""
from pathlib import Path

def change(path,start,end,body):
    code=path.read_text()
    i=code.index(start)
    j=code.index(end,i+len(start))
    path.write_text(code[:i]+body+'\n'+code[j:])

def replace(path,old,new):
    code=path.read_text()
    assert code.count(old)==1,old
    path.write_text(code.replace(old,new))

def shared(d):
    s=d/'shared.rs'
    change(s,'        match wait {','\n    }','''
        match ad_bindings::ad_lease(wait,false).unwrap() {
            1=>hold(self.0.lease(),revision,then),
            2=>hold(self.0.try_lease(),revision,then),
            _=>unreachable!(),
        }''')
    change(s,'    let lease = lease.map_err','\n}', '''
    let (status,observed)=match &lease {
        Err(SecretError::Busy)=>(1,None),
        Err(_)=>(2,None),
        Ok(l)=>match ad_bindings::ad_lease(false,true).unwrap() {
            3=>(0,committed_revision(l).ok()), _=>unreachable!()
        }
    };
    let result=match ad_bindings::ad_hold(status,observed.is_some(),revision,observed.unwrap_or_default()).unwrap() {
        0=>{then(); Ok(())}, 1=>Err(Unheld::Busy), 2=>Err(Unheld::Unreadable),
        3=>Err(Unheld::Moved), _=>unreachable!()
    };
    drop(lease);
    result''')
    change(s,'        let pending = std::mem::take', '\n    }','''
        let mut job=ad_bindings::AdPending::default();
        let mut pending=Vec::new().into_iter();
        let mut done=None;
        loop {
            match ad_bindings::ad_pending(&mut job,u64::try_from(pending.len()).unwrap()).unwrap() {
                3=>pending=std::mem::take(&mut *self.pending()).into_iter(),
                1=>done=Some(self.keep(refresh.run(&*self.backend,&Dyn(transport)))),
                2=>{
                    let completion=pending.next().unwrap();
                    done=Some(self.keep(completion.commit(&*self.backend)));
                }
                0=>return done.unwrap(),
                _=>unreachable!()
            }
        }''')
    change(s,'        match commit {','/// A transport as a trait object.', '''        let code=match &commit {
            Commit::Done(_)=>None,
            Commit::Again(e,_)=>Some(exact_auth_oauth::AuthOutcome::from(*e).code),
        };
        let action=ad_bindings::ad_commit(code.is_some(),code.unwrap_or_default().as_bytes()).unwrap();
        match (action,commit) {
            (0,Commit::Done(result))=>result,
            (1,Commit::Again(error,completion))=>{enqueue(&mut *self.pending(),completion);Err(error)}
            (2,Commit::Again(error,_))=>Err(error),
            _=>unreachable!()
        }
    }
}
''')
    change(s,'    sign_in: Mutex<Option<Reservation>>','/// A credential store shared', '''
    sign_in: Mutex<ad_bindings::AdReservation>,
}
impl Logins {
    fn reserved(&self)->MutexGuard<'_,ad_bindings::AdReservation> {
        self.sign_in.lock().unwrap_or_else(|e|e.into_inner())
    }
    pub(crate) fn reserve(&self,door:u128,attempt:u64,revision:u64)->bool {
        ad_bindings::ad_book(&mut *self.reserved(),(door>>64) as u64,door as u64,attempt,revision).unwrap()
    }
    pub(crate) fn release(&self,door:u128) {
        ad_bindings::ad_unbook(&mut *self.reserved(),(door>>64) as u64,door as u64).unwrap();
    }
    pub(crate) fn admits(&self,door:u128,attempt:u64)->Option<u64> {
        let slot=self.reserved();
        ad_bindings::ad_reserved(&*slot,(door>>64) as u64,door as u64,attempt).unwrap().then_some(slot.revision)
    }
}
''')
    with s.open('a') as output:
        output.write('''
pub(crate) fn enqueue<T>(slots: &mut Vec<T>, payload: T) {
    let grow=ad_bindings::ad_growth(slots.len().try_into().unwrap(),
        slots.capacity().try_into().unwrap(), (isize::MAX as usize / std::mem::size_of::<T>().max(1)) as u64).unwrap();
    slots.reserve_exact(usize::try_from(grow).expect("invalid queue loan"));
    slots.push(payload);
}
''')
    from . import fence
    fence.install(d/'fence.rs')
