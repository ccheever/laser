"""Keep Rust payloads in typed slots. Only the K owners alter ticket state."""
from .bridges import change, replace


def install(d):
    door=d/'door.rs'
    s=d/'sign_in.rs'
    replace(door,'pub(crate) attempts: u64,','pub(crate) login_state: [u64;5],')
    replace(door,'attempts: 0,','login_state: [0;5],')
    replace(s,'    nonce: u64,\n    /// The callback,','    /// The callback,')
    replace(s,'self.attempts += 1;', '''let active=!ad_bindings::ad_attempt(&mut self.login_state,0,0,0).unwrap();''')
    replace(s,'let active=self.attempt.is_some();','let sequence=self.login_state[0];')
    replace(s,'logins.reserve(self.id,self.attempts,revision)','logins.reserve(self.id,sequence,revision)')
    replace(s,'attempt: self.attempts,','attempt: sequence,')
    replace(s,'nonce: kept.nonce,','')
    replace(s,'if action==1 { let kept=self.kept.take().unwrap();','''if action==1 {
            let kept=self.kept.take().unwrap();
            assert!(ad_bindings::ad_attempt(&mut self.login_state,1,ticket.generation,kept.nonce).unwrap());''')
    replace(s,'self.attempt = None;', '''assert!(ad_bindings::ad_attempt(&mut self.login_state,3,0,0).unwrap());
            self.attempt = None;''')
    replace(s,'let url = request.authorize_url;', '''assert!(ad_bindings::ad_attempt(&mut self.login_state,1,ticket.generation,request.nonce_generation).unwrap());
                let url=request.authorize_url;''')
    replace(s,'nonce: request.nonce_generation,','')
    replace(s,'attempt.callback = Some(callback);','''assert!(ad_bindings::ad_attempt(&mut self.login_state,2,0,0).unwrap());
                attempt.callback=Some(callback);''')
    replace(s,'self.attempt.take()','''assert!(ad_bindings::ad_attempt(&mut self.login_state,3,0,0).unwrap());
        self.attempt.take()''')
    replace(s,'if let Some(attempt) = self.take_attempt() {\n            self.controller.cancel_sign_in(attempt.nonce);','''let nonce=self.login_state[4];
        if self.take_attempt().is_some() {
            self.controller.cancel_sign_in(nonce);''')
    change(s,'        let attempt = self.attempt.as_ref()?;', '\n    }','''
        let a=&self.login_state;
        if a[1]==0 {return None}
        ad_bindings::ad_awaiting((self.id>>64) as u64,self.id as u64,a[2],a[3],
            (ticket.door>>64) as u64,ticket.door as u64,ticket.generation,ticket.attempt,
            self.generation(),a[1]==2,exchanging).unwrap().then_some(a[4])''')
