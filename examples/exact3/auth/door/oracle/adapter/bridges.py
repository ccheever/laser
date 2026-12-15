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
    f=d/'fence.rs'
    replace(f,'self.live.load(SeqCst) != self.opened','ad_bindings::ad_passed(self.opened,self.live.load(SeqCst)).unwrap()')
    change(f,'            if !self.passed() {','\n        };','''            match ad_bindings::ad_fence(self.opened,self.live.load(SeqCst),then.is_some()).unwrap() {
                0=>(), 1=>out=then.take().map(|then|then()), 2=>out=None, _=>unreachable!()
            }''')
    replace(f,'held.ok().and(out)','ad_bindings::ad_publish(held.is_ok(),out.is_some()).unwrap().then_some(out).flatten()')

def work(d):
    w=d/'work.rs'
    change(w,'    headers.iter().any','\n}', '''
    headers.iter().any(|(name,value)|ad_bindings::ad_credentialed(name.as_bytes(),value.as_bytes()).unwrap())''')
    change(w,'    match kind {','\n}', '''
    let tag=match kind {
        FailureKind::Network=>0, FailureKind::Timeout=>1, FailureKind::Refused=>2,
        FailureKind::Status=>3, FailureKind::Decode=>4,
    };
    let mut text=[0;64];
    let n=ad_bindings::ad_scrubbed(tag,&mut text).unwrap();
    String::from_utf8(text[..n as usize].to_vec()).unwrap()''')
    replace(w,'value.contains(handle.as_str())','ad_bindings::ad_bearer(value.as_bytes(),handle.as_bytes()).unwrap()')
    change(w,'        self.follow();','        let oauth = self.config.auth.access_secret.as_str();','''
        self.follow();
        let resend=work.capability.resend.as_ref();
        match ad_bindings::ad_dispatch(self.contended,self.is_live(&work.capability),resend.is_some(),resend.is_some_and(Resend::cancelled)).unwrap() {
            0=>return Err(Verdict::StaleGeneration),
            1=>return Err(self.delay(work)),
            2 if !self.admitted(&work.capability)=>return Err(Verdict::StaleGeneration),
            2|3=>(),
            _=>unreachable!(),
        }''')
    replace(w,'let (busy, expired) = (Cell::new(false), Cell::new(false));','let failure=Cell::new(0);')
    change(w,'                let moved = *error','            })','''
                failure.set(ad_bindings::ad_read_error(*error==AuthError::StorageBusy,*error==AuthError::StaleGeneration,*error==AuthError::ExpiredToken,refreshable).unwrap());''')
    change(w,'                match (held, sent) {','            Err(message) => {','''
                match ad_bindings::ad_handoff(held.is_ok(),sent.is_some(),held==Err(Unheld::Busy)).unwrap() {
                    1=>Ok(sent.unwrap()), 2=>Err(self.delay(work)), _=>Err(Verdict::StaleGeneration)
                }
            }''')
    replace(w,'            Err(message) => {','''            Err(message) => {
                match ad_bindings::ad_fill_failure(failure.get(),resend.is_some(),resend.is_some_and(Resend::retry)).unwrap() {
                    1=>return Err(self.delay(work)),
                    2=>return Err(self.park(&work.capability,Reply::Failed{kind:FailureKind::Refused,message},turn)),
                    3=>(),
                    _=>unreachable!(),
                }''')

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

def refresh(d):
    r=d/'refresh.rs'
    replace(r,'const JOINED: Duration = Duration::from_millis(200);','fn joined() -> Duration {Duration::from_millis(ad_bindings::ad_join_ms().unwrap())}')
    r.write_text(r.read_text().replace(' + JOINED',' + joined()'))
    replace(r,'!self.parked.is_empty() || self.landed.is_some()','ad_bindings::ad_waiting(!self.parked.is_empty(),self.landed.is_some()).unwrap()')
    replace(r,'self.state.load(SeqCst) & CANCELLED != 0','ad_bindings::ad_cancelled(self.state.load(SeqCst)).unwrap()')
    replace(r,'!self.retry && parked.is_ok()','ad_bindings::ad_can_park(parked.unwrap_or_else(|x|x),self.retry).unwrap()')
    replace(r,'Some(was & CANCELLED | SPENT)','Some(ad_bindings::ad_spend(was).unwrap())')
    replace(r,'matches!(error, AuthError::TokenHttp(_)) || AuthOutcome::from(error).retryable','ad_bindings::ad_retryable(matches!(error,AuthError::TokenHttp(_)),AuthOutcome::from(error).retryable).unwrap()')
    change(r,'        match done.result {','\n    }','''
        match ad_bindings::ad_land(done.result==Ok(Refreshed::Joined),done.result==Err(AuthError::StorageBusy),done.result.is_err()).unwrap() {
            1=>self.refresh.joined=Some(Instant::now()+joined()),
            2=>self.fail_parked(Some((&done.ticket,done.result.unwrap_err()))),
            _=>()
        }''')
    replace(r,'resend.state.fetch_or(CANCELLED, SeqCst)','resend.state.try_update(SeqCst,SeqCst,|v|Some(ad_bindings::ad_cancel(v).unwrap())).unwrap()')
    change(r,'        if resend.retry {','        let turn = resend.turn.load','''
        let status=match reply {Reply::Response{status,..}=>*status as u32,_=>0};
        match ad_bindings::ad_intercept(resend.retry,resend.state.load(SeqCst),status).unwrap() {
            0=>return None,
            1=>return Some(Verdict::StaleGeneration),
            2 if self.controller.refresh().is_none() || !self.admitted(capability)=>return None,
            2=>(),
            _=>unreachable!()
        }''')
    replace(r,'match turn < self.controller.turn() {','match ad_bindings::ad_parked(PARKED,true,true,turn,self.controller.turn()).unwrap()==2 {')
    change(r,'        if let Some((_, alive)) = &self.refresh.out {','        self.refresh.attempts += 1;', '''
        let alive=self.refresh.out.as_ref().is_some_and(|(_,a)|a.strong_count()>0);
        if !alive {self.refresh.out=None;}
        let waiting=self.refresh.joined.is_some_and(|deadline|Instant::now()<deadline);
        let ready=|available,issued,current| ad_bindings::ad_advance_refresh(
            !self.refresh.parked.is_empty(),self.contended,alive,waiting,available,issued,current).unwrap();
        if ready(false,0,0)==0 {return}
        let turn=self.controller.turn();
        let refresh=self.controller.refresh();
        match ready(refresh.is_some(),refresh.as_ref().map_or(0,|r|r.turn()),turn) {
            0=>return,
            1=>{self.refresh.joined=None; return self.fail_parked(None)},
            2=>self.refresh.joined=None,
            _=>unreachable!(),
        }
        let refresh=refresh.unwrap();''')
    replace(r,'if self.refresh.sorted == now {','if !ad_bindings::ad_sort(self.refresh.sorted.0,self.refresh.sorted.1,now.0,now.1).unwrap() {')
    change(r,'            let live = parked.state.load','\n        }\n    }','''
            let state=parked.state.load(SeqCst);
            let live=self.is_live(capability);
            let admitted=state==PARKED && live && self.admitted(capability);
            match ad_bindings::ad_parked(state,live,admitted,parked.turn,now.0).unwrap() {
                0=>{spend(&parked.state);},
                1=>self.refresh.parked.push(parked),
                2=>{parked.state.store(SPENT,SeqCst);self.work.push(parked.work);},
                _=>unreachable!()
            }''')
    replace(r,'if under.is_some_and(|under| under != (parked.revision, parked.turn)) {','''let (rev,turn)=under.unwrap_or_default();
            if !ad_bindings::ad_fail_parked(under.is_some(),rev,turn,parked.revision,parked.turn).unwrap() {''')
    change(r,'/// Set beside any of the above','/// What a refresh step is for','')
    change(r,'    pub(crate) fn fresh(&self)', '    pub(crate) fn answered(&self)', '')
