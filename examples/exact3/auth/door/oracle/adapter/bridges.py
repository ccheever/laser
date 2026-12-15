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
    change(s,'    let lease = lease.map_err','\n}', '''
    let (status,observed)=match &lease {
        Err(SecretError::Busy)=>(1,None),
        Err(_)=>(2,None),
        Ok(l)=>(0,committed_revision(l).ok()),
    };
    let result=match ad_bindings::ad_hold(status,observed.is_some(),revision,observed.unwrap_or_default()).unwrap() {
        0=>{then(); Ok(())}, 1=>Err(Unheld::Busy), 2=>Err(Unheld::Unreadable),
        3=>Err(Unheld::Moved), _=>unreachable!()
    };
    drop(lease);
    result''')
    change(s,'        if pending.is_empty()', '\n    }','''
        let count=u32::try_from(pending.len()).unwrap();
        let mut pending=pending.into_iter().enumerate();
        let mut index=0;
        let mut done=Ok(Refreshed::Superseded);
        loop {
            match ad_bindings::ad_rotation(count,index).unwrap() {
                0=>return done,
                1=>return self.keep(refresh.run(&*self.backend,&Dyn(transport))),
                2=>{
                    let (i,completion)=pending.next().unwrap();
                    done=self.keep(completion.commit(&*self.backend));
                    index=i as u32+1;
                }
                _=>unreachable!()
            }
        }''')
    change(s,'fn unstored(error:','\n}', '''fn unstored(error: AuthError) -> bool {
        ad_bindings::ad_unstored(exact_auth_oauth::AuthOutcome::from(error).code.as_bytes()).unwrap()''')
    change(s,'    sign_in: Mutex<Option<Reservation>>','/// A credential store shared', '''
    sign_in: Mutex<[u64;5]>,
}
impl Logins {
    fn reserved(&self)->MutexGuard<'_,[u64;5]> {
        self.sign_in.lock().unwrap_or_else(|e|e.into_inner())
    }
    pub(crate) fn reserve(&self,door:u128,attempt:u64,revision:u64)->bool {
        ad_bindings::ad_reserve(&mut *self.reserved(),(door>>64) as u64,door as u64,attempt,revision).unwrap()
    }
    pub(crate) fn release(&self,door:u128) {
        ad_bindings::ad_release(&mut *self.reserved(),(door>>64) as u64,door as u64).unwrap();
    }
    pub(crate) fn admits(&self,door:u128,attempt:u64)->Option<u64> {
        let slot=self.reserved();
        ad_bindings::ad_admits(&*slot,(door>>64) as u64,door as u64,attempt).unwrap().then_some(slot[4])
    }
}
''')
    f=d/'fence.rs'
    replace(f,'self.live.load(SeqCst) != self.opened','ad_bindings::ad_passed(self.opened,self.live.load(SeqCst)).unwrap()')
    change(f,'            if !self.passed() {','\n        };','''            match ad_bindings::ad_fence(self.opened,self.live.load(SeqCst),then.is_some()).unwrap() {
                0=>(), 1=>out=then.take().map(|then|then()), 2=>out=None, _=>unreachable!()
            }''')
    replace(f,'held.ok().and(out)','ad_bindings::ad_publish(held.is_ok(),out.is_some()).unwrap().then_some(out).flatten()')
