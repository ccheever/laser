from pathlib import Path
here=Path(__file__).parent

def adapt(host,part):
    host=host.replace('use std::collections::HashMap;', 'use crate::k;')
    host=part(host,'    /// Protected data became available before','    /// The sign-in configuration','    frame: [u64;12],')
    host=part(host,'    /// Whether the app is active','    /// The manifest','')
    host=part(host,"    /// The door's generation", '    failure: Option<String>', '''    rows: Vec<u64>,
    in_flight: Vec<Flight>,''')
    host=host.replace('origin.active = startup == Startup::Active;', 'k::ao_start(&mut origin.frame,startup==Startup::Active).unwrap();')
    host=host.replace('pending_unlock: false,','frame: {let mut frame=[0;12]; k::ao_start(&mut frame,true).unwrap(); frame},').replace('active: true,','')
    host=part(host,'            shown: None,','            failure: None,','            rows: Vec::new(), in_flight: Vec::new(),')
    host=host.replace('if self.store.is_some() {','let action=k::ao_install(&mut self.frame).unwrap();\n        if action==0 {')
    host=host.replace('self.active && self.open()', 'action==2 && self.open()')
    host=host.replace('self.active = true;', 'k::ao_start(&mut self.frame,true).unwrap();')
    host=host.replace('fn open(&mut self) -> bool {','fn open(&mut self) -> bool {\n        if !k::ao_open(&mut self.frame).unwrap(){return false;}')
    host=host.replace('std::mem::take(&mut self.pending_unlock) && locked','k::ao_loaded(&mut self.frame,locked).unwrap()')
    host=part(host,'        let (Some(_), Some(store), Some(auth))', '        let (inner, auth)', '''        if !k::ao_unlock(&mut self.frame,self.door.is_some(),self.store.is_some() && self.auth.is_some()).unwrap(){return;}
        let store=self.shared().unwrap();
        let auth=self.auth.as_ref().unwrap();''')
    host=host.replace('if let Some(landed) = self.starting.as_ref().and_then(|(start, _)| start.take()) {','''let ready=self.starting.as_ref().and_then(|(start, _)| start.take());
        if k::ao_pump(ready.is_some(),false,self.door.is_some()).unwrap()==1 {
            let landed=ready.unwrap();''')
    host=host.replace('if let Some(read) = self.unlocking.as_ref().and_then(Start::take) {','''let unlocked=self.unlocking.as_ref().and_then(Start::take);
        if k::ao_pump(false,unlocked.is_some(),self.door.is_some()).unwrap()==2 {
            let read=unlocked.unwrap();''')
    host=host.replace('        self.pump_door()','        k::ao_pump(false,false,self.door.is_some()).unwrap()==3 && self.pump_door()')
    host=part(host,'        let Some(door) = self.door.as_mut() else {','            let verdict = match completion {','''        for completion in self.inbox.take() {
            match &completion {
                Completion::Authorized(..)=>{},
                Completion::Exchanged(id,..)|Completion::Refreshed(id,..)|Completion::Answered(id,..)|Completion::Unsent(id)=>{self.retire(*id,false);}
            }
            let door=self.door.as_mut().unwrap();''')
    host=host.replace('self.in_flight.remove(&id);','')
    host=part(host,'            if verdict == Verdict::StaleGeneration', '        door.pump();','''            k::ao_verdict_stale(&mut self.frame,verdict==Verdict::StaleGeneration).unwrap();
        }
        let door=self.door.as_mut().unwrap();''')
    host=host.replace('self.requests += 1;', '').replace('let id = self.requests + 1;', 'let id = k::ao_next(&self.frame).unwrap();').replace('let id = self.requests;', 'let id = k::ao_next(&self.frame).unwrap();').replace('self.requests = id;','')
    host=host.replace('self.in_flight.insert(id, flight);','''self.rows.resize(self.rows.len()+2,0);
                assert_eq!(k::ao_issue(&mut self.frame,&mut self.rows,flight.generation).unwrap(),id);
                self.in_flight.push(flight);''')
    host=part(host,'        self.cancel(|flight|', '        self.follow_engine()', '''        self.cancel(1,0,&cancelled,None);
        self.cancel(2,0,&[],open.as_ref());''')
    flights=(here/'flights.rs').read_text()
    host=part(host,'    fn follow_engine(', '    pub fn cancelled(',flights)
    host=host.replace('self.cancel(|_| true);','self.cancel(4,0,&[],None);')
    host=host.replace('if mount == 0 || mount != self.mount {','if !k::ao_engine(mount,self.mount()).unwrap() {')
    for key,slot in [('mount',6),('stale',8),('cancelled',9)]:
        host=host.replace('        self.'+key+'\n','        self.frame['+str(slot)+']\n')
    host=part(host,'        let reading = self.starting', '    }\n', '''        k::ao_settled(door,self.starting.is_some(),self.unlocking.is_some(),self.inbox.outstanding() as u64).unwrap()''')
    host=host.replace('self.failure.clone().or(door.map(str::to_owned))','''match k::ao_failure(self.failure.is_some(),door.is_some()).unwrap(){
            1=>self.failure.clone(),2=>door.map(str::to_owned),_=>None,
        }''')
    host=host.replace('use exact_apple_auth::answer;', '''fn answer(end:exact_apple_auth::SheetEnd,url:&str)->Result<String,exact_auth_oauth::AuthError>{
    let mut bytes=vec![0;url.len()];
    match k::aa_answer(end as u32,url.as_bytes(),&mut bytes).unwrap(){
        -1=>Err(exact_auth_oauth::AuthError::AccessDenied),
        -2=>Err(exact_auth_oauth::AuthError::AuthorizationRefused),
        n=>{bytes.truncate(n.try_into().unwrap());Ok(String::from_utf8(bytes).unwrap())}
    }
}''')
    return host
