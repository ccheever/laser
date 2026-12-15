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
        let mut job=[0;3];
        let mut pending=Vec::new().into_iter();
        let mut done=None;
        loop {
            match ad_bindings::ad_batch(&mut job,u32::try_from(pending.len()).unwrap()).unwrap() {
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
    with s.open('a') as output:
        output.write('''
pub(crate) fn enqueue<T>(slots: &mut Vec<T>, payload: T) {
    let grow=ad_bindings::ad_queue(slots.len().try_into().unwrap(),
        slots.capacity().try_into().unwrap_or(u32::MAX)).unwrap();
    slots.reserve_exact(usize::try_from(grow).expect("invalid queue loan"));
    slots.push(payload);
}
''')
    from . import fence
    fence.install(d/'fence.rs')

def sign_in(d):
    s=d/'sign_in.rs'
    replace(s,'let answer = match open.map(|revision| committed.holding(revision, true, &mut || {})) {','''let held=open.map(|revision|committed.holding(revision,true,&mut ||{}));
        let answer=match ad_bindings::ad_exchange(open.is_some(),held==Some(Ok(())),held==Some(Err(Unheld::Busy))).unwrap() {''')
    replace(s,'Some(Ok(())) => {','1 => {')
    replace(s,'Some(Err(Unheld::Busy)) => None,','2 => None,')
    replace(s,'let Some(answer) = reply.answer else {','''let next=ad_bindings::ad_answer(reply.answer.is_some(),self.contended).unwrap();
        if next==1 {''')
    replace(s,'*self.slot.borrow_mut() = Slot::Answer(Some(answer));','*self.slot.borrow_mut() = Slot::Answer(reply.answer);')
    replace(s,'let result = match self.contended {','let result = match next==2 {')
    replace(s,'if self.attempt.is_some() || !logins.reserve(self.id, self.attempts, revision) {','''let active=self.attempt.is_some();
        let acquired=!active && logins.reserve(self.id,self.attempts,revision);
        let action=ad_bindings::ad_begin(active,acquired,self.kept.is_some()).unwrap();
        if action==0 {''')
    replace(s,'if let Some(kept) = self.kept.take() {','if action==1 { let kept=self.kept.take().unwrap();')
    replace(s,'let unread = match after {','''let next=ad_bindings::ad_try_exchange(matches!(after,Slot::Record(Some(_))),matches!(result,Err(AuthError::TokenTransport)),matches!(result,Err(AuthError::NoPendingSignIn)),matches!(result,Err(AuthError::StaleSignIn))).unwrap();
        let unread = match after {''')
    replace(s,'if matches!(result, Err(AuthError::TokenTransport)) =>','if next==1 =>')
    replace(s,'Err(error @ (AuthError::NoPendingSignIn | AuthError::StaleSignIn)) => Err(error),','Err(error) if next==2 => Err(error),')
    replace(s,'if !outcome.ok && outcome.retryable {','if ad_bindings::ad_settle_attempt(outcome.ok,outcome.retryable).unwrap() {')
