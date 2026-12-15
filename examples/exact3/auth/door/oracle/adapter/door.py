from .bridges import replace,change
from pathlib import Path

def install(d):
    f=d/'door.rs'
    change(f,'        if opened.account_partition().is_none()', '        let slot = Rc','''
        let mut reason=[0;128];
        let n=ad_bindings::ad_open(opened.account_partition().is_some(),&mut reason).unwrap();
        if n!=0 {return Err(String::from_utf8(reason[..n as usize].to_vec()).unwrap())}''')
    change(f,'    pub fn phase(&self)', '    /// The account key whose','''
    fn stage_tag(&self)->u32 {
        match self.stage {
            Stage::Outside(..)=>0,Stage::Starting(..)=>1,Stage::Inside(..)=>2,
            Stage::Closing(_)=>3,Stage::Failed=>4,Stage::Retrying(_)=>5,
        }
    }
    fn outstanding(&self)->u64 {
        if let Stage::Inside(started,_)=&self.stage {started.outstanding as u64} else {0}
    }
    pub fn phase(&self)->Phase {
        match ad_bindings::ad_phase(self.stage_tag()).unwrap() {
            0=>Phase::Outside,1=>Phase::Starting,2=>Phase::Inside,3=>Phase::Closing,4=>Phase::Failed,
            _=>unreachable!()
        }
    }
''')
    replace(f,'pub fn partition(&self) -> Option<&str> {','''pub fn partition(&self) -> Option<&str> {
        if !ad_bindings::ad_partition(self.stage_tag()).unwrap(){return None}''')
    change(f,'    pub fn settled(', '\n    }','''    pub fn settled(&self)->bool {
        ad_bindings::ad_settled(self.stage_tag(),self.outstanding(),self.contended,self.refresh.waiting()).unwrap()''')
    change(f,'    pub fn read_landed(', '\n    }','''    pub fn read_landed(&self)->bool {
        ad_bindings::ad_landed(self.stage_tag(),self.outstanding()).unwrap()''')
    change(f,'    pub fn pump(', '\n    }','''    pub fn pump(&mut self) {
        let mut last=0;
        let mut replies=Vec::new().into_iter();
        let mut answered=false;
        loop {
            let due=last==4 && self.retry.is_some_and(|at|Instant::now()>=at);
            last=ad_bindings::ad_pump(last,self.stage_tag(),self.contended,replies.len()!=0,due,answered).unwrap();
            match last {
                0=>break,
                1=>self.follow(),
                2=>replies=std::mem::take(&mut self.replies).into_iter(),
                3=>{let (c,r)=replies.next().unwrap();self.hand_reply(&c,r);},
                4=>{self.replies.extend(replies.by_ref());self.land_held();},
                5=>{self.retry=None;if let Stage::Retrying(_)=self.stage{self.stage=self.enter();}},
                6|11|13=>self.advance(),
                7=>self.collect_work(),
                8=>answered=self.answer_calls(),
                9=>if let Stage::Inside(s,_)=&mut self.stage{s.pump();},
                10=>if let Stage::Outside(e,_)=&mut self.stage{refuse_outside(e)},
                12=>self.advance_refresh(),
                _=>unreachable!(),
            }
        }''')
    replace(f,'call.capability.generation == generation','ad_bindings::ad_take(call.capability.generation,generation).unwrap()')
    replace(d/'work.rs','work.capability.generation == generation','ad_bindings::ad_take(work.capability.generation,generation).unwrap()')
    replace(f,'match (held, reply) {','match ad_bindings::ad_deliver(held.is_ok(),held==Err(Unheld::Busy),reply.is_some()).unwrap() {')
    replace(f,'(Ok(()), _) => {','1 => {')
    replace(f,'(Err(Unheld::Busy), Some(reply)) => {','2 => {let reply=reply.unwrap();')
    change(f,'        capability.door == self.id','\n    }','''
        ad_bindings::ad_live((self.id>>64) as u64,self.id as u64,self.generation(),self.controller.snapshot().generation,
            self.verified,self.opened,(capability.door>>64) as u64,capability.door as u64,capability.generation,capability.login).unwrap()''')
    replace(f,'!self.contended && (moved != Ok(false) || self.opened != self.verified)','ad_bindings::ad_follow(self.contended,moved==Ok(false),self.verified,self.opened).unwrap()')
    replace(f,'match call.source.as_str() {','match ad_bindings::ad_source(call.source.as_bytes()).unwrap() {')
    for n,source in enumerate(['exactAccount','exactSignIn','exactSignOut'],1):
        replace(f,'"'+source+'" =>',str(n)+' =>')
    change(f,'        let wanted = (snapshot.state','\n    }','''
        let state=crate::account::tag(snapshot.state);
        let (previous,refused,login,key,prior)=match &self.stage {
            Stage::Outside(_,under)=>(crate::account::tag(under.state),under.refused,under.login,"",under.error.as_str()),
            Stage::Inside(_,key)|Stage::Starting(_,key)|Stage::Retrying(key)=>(0,false,self.login,key.as_str(),""),
            _=>(0,false,0,"",""),
        };
        ad_bindings::ad_moving(self.stage_tag(),state,previous,refused,snapshot.generation,login,self.opened,self.verified,
            key.as_bytes(),snapshot.account_key.as_bytes(),snapshot.error.as_bytes(),prior.as_bytes()).unwrap()''')
    replace(f,'let own = busy && self.released.as_deref() == Some(key.as_str());','''let next=ad_bindings::ad_refused(busy,self.released.is_some(),key.as_bytes(),
            self.released.as_deref().unwrap_or_default().as_bytes(),self.retries).unwrap();''')
    replace(f,'if own && self.retries < RETRIES {','if next>0 {')
    replace(f,'self.retries += 1;','self.retries=next as u32;')
    replace(f,'if own {','if next<0 {')
    change(f,'const RETRY: Duration','const RETRIES: u32 = 100;', 'fn retry_delay()->Duration { Duration::from_millis(ad_bindings::ad_retry_ms().unwrap()) }')
    f.write_text(f.read_text().replace('const RETRIES: u32 = 100;','').replace(' + RETRY',' + retry_delay()'))
    p=d/'product.rs'
    change(p,'            let platform = (self.platform)();','\n        })','''
            let mut last=0;
            let mut platform=None;
            let mut inputs=Some((selection,origin));
            let mut result=None;
            loop {
                last=ad_bindings::ad_product(last,matches!(result,Some(Ok(_))),cfg!(not(target_os="android"))).unwrap();
                match last {
                    0|4=>return result.unwrap(),
                    1=>platform=Some((self.platform)()),
                    2=>{
                        let (selection,origin)=inputs.take().unwrap();
                        result=Some(Collecting::opened_with_accounts(selection,session,platform.take().unwrap(),viewport,origin));
                    }
                    #[cfg(not(target_os="android"))]
                    3=>result.as_mut().unwrap().as_mut().unwrap().set_row_pairs(self.row_pairs),
                    _=>unreachable!(),
                }
            }''')
    change(f,'/// Maximum size of an account-scoped','#[cfg(test)]',Path(__file__).with_name('kept.inc').read_text())
    change(f,'    pub fn deadline(&self)', '\n    }','''    pub fn deadline(&self)->Option<Instant>{
        let busy=self.contended.then(||Instant::now()+retry_delay());
        let refresh=if self.contended {None}else{self.refresh.deadline()};
        let bound=match &self.stage{Stage::Starting(s,_)=>Some(s.deadline()),_=>None};
        let choose=|bound_first|ad_bindings::ad_deadline(self.contended,self.retry.is_some(),refresh.is_some(),
            refresh<self.retry,bound.is_some(),bound_first).unwrap();
        let times=[None,busy,self.retry,refresh,bound];
        let candidate=times[choose(false) as usize];
        times[choose(bound<candidate) as usize]
    ''')
    replace(f,'if snapshot.state == AccountState::SignedIn {','if ad_bindings::ad_enter(crate::account::tag(snapshot.state)).unwrap() {')
    change(f,'        self.stage = match std::mem::replace(&mut self.stage, Stage::Failed)', '        self.advance();','''
        let action=ad_bindings::ad_leave(self.stage_tag()).unwrap();
        let old=std::mem::replace(&mut self.stage,Stage::Failed);
        self.stage=match (action,old) {
            (1,Stage::Inside(started,key))=>{
                self.released=Some(key);
                let wake=self.wake.clone();
                Stage::Closing(started.begin_close(move||wake()))
            }
            (2,closing)=>closing,
            (3,Stage::Starting(_,key)|Stage::Retrying(key))=>{
                self.released=Some(key);
                self.retry=None;
                self.enter()
            }
            (4,_)=>{self.retry=None;self.enter()}
            _=>unreachable!()
        };''')
    change(f,'    fn advance(&mut self)', '\n    }','''    fn advance(&mut self) {
        loop {
            let tag=self.stage_tag();
            let action=ad_bindings::ad_advance(tag,0).unwrap();
            if action==0 {return}
            let old=std::mem::replace(&mut self.stage,Stage::Failed);
            self.stage=match (action,old) {
                (1,Stage::Starting(starting,key))=>{
                    let step=starting.pump();
                    let code=match &step {Progress::Waiting(_)=>1,Progress::Ready(_)=>2,Progress::Refused(_)=>3};
                    match (ad_bindings::ad_advance(tag,code).unwrap(),step) {
                        (0,Progress::Waiting(s))=>Stage::Starting(s,key),
                        (3,Progress::Ready(s))=>self.inside(s,key),
                        (4,Progress::Refused(why))=>self.refused(why,key),
                        _=>unreachable!()
                    }
                }
                (2,Stage::Closing(c))=>{
                    let step=c.pump();
                    let code=match &step {CloseProgress::Closing(_)=>1,CloseProgress::Closed(_)=>2};
                    match (ad_bindings::ad_advance(tag,code).unwrap(),step) {
                        (0,CloseProgress::Closing(c))=>Stage::Closing(c),
                        (5,CloseProgress::Closed(ended))=>{
                            self.released=None;
                            self.ended=Some(ended);
                            self.stage=self.enter();
                            continue;
                        }
                        _=>unreachable!()
                    }
                }
                _=>unreachable!()
            };
            return
        }''')
