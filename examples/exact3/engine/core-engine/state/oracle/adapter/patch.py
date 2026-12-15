"""Replace methods in scratch only. Keep the original types and tests."""
from pathlib import Path
import re
from reference import copyif,workspace

def replace(code,name,body):
    start=code.index('{',code.index('fn '+name))
    end=code.index('\n    }',start)
    return code[:start+1]+'\n'+body+code[end:]

def state(code):
    code=replace(code,'next_index(','''        state_k::ce_next_index(self.forgotten,self.turns.len().try_into().unwrap()).unwrap()''')
    code=replace(code,'since(','''        let at=state_k::ce_since(self.forgotten,from,self.turns.len().try_into().unwrap()).unwrap();
        self.turns[at as usize..].to_vec()''')
    code=replace(code,'forget(','''        let to=state_k::ce_forget(self.forgotten,before,self.turns.len().try_into().unwrap()).unwrap();
        self.turns.drain(..(to-self.forgotten) as usize);
        self.forgotten=to;
        let ids:Vec<_>=self.refused.iter().map(|r|r.0).collect();
        let cut=state_k::ce_state_lower_bound(&ids,to).unwrap();
        self.refused.drain(..cut as usize);
        release_room(&mut self.turns);
        release_room(&mut self.refused);
        to''')
    code=replace(code,'reason(','''        let ids:Vec<_>=self.refused.iter().map(|r|r.0).collect();
        let index=state_k::ce_reason(&ids,turn).unwrap();
        Some(&self.refused[index.checked_sub(1)? as usize].1)''')
    code=replace(code,'delta_allowed(','''        #[cfg(test)]
        let full=seed==Seed::FullProjection;
        #[cfg(not(test))]
        let full=false;
        #[cfg(exact_native)]
        let flags=(self.sites.snap,self.sites.reorder);
        #[cfg(not(exact_native))]
        let flags=(false,false);
        state_k::ce_delta_allowed(allowed,full,flags.0,flags.1,self.status.recovering()).unwrap()''')
    code=re.sub(r'(self\.(?:insets\[\d\]|viewport\.\w+)) as f32 / 64\.0',r'f32::from_bits(state_k::ce_state_points(\1).unwrap())',code)
    return code

def clock(code):
    code=code.replace('if (floor..=MAX_CLOCK).contains(&sample) {\n        sample\n    } else {\n        floor\n    }','state_k::ce_clamp_clock(sample,floor).unwrap()')
    for name,body in CLOCK.items():
        code=replace(code,name,body)
    return code

def install(rust,tmp):
    root=workspace(rust,tmp)
    package=root/'engine/core-engine'
    src=package/'src'
    dep=package/'state-k'
    dep.mkdir(exist_ok=True)
    (dep/'Cargo.toml').write_text('[package]\nname="state-k"\nversion="0.1.0"\nedition="2021"\n[lib]\npath="lib.rs"\n')
    copyif(tmp/'state_k.rs',dep/'lib.rs')
    (dep/'build.rs').write_text('fn main(){println!("cargo:rustc-link-search=native={}",env!("CE_STATE_ABI"));println!("cargo:rustc-link-lib=static=state_k");println!("cargo:rerun-if-changed={}/libstate_k.a",env!("CE_STATE_ABI"));}')
    m=package/'Cargo.toml'
    m.write_text(m.read_text().replace('[dependencies]','[dependencies]\nstate-k={path="state-k"}',1))
    lock=root/'Cargo.lock'
    data=lock.read_text()
    at=data.index('dependencies = [',data.index('name = "exact-core-engine"'))+len('dependencies = [')
    lock.write_text(data[:at]+'\n "state-k",'+data[at:]+'\n[[package]]\nname = "state-k"\nversion = "0.1.0"\n')
    for name in ['journal','refusal']:
        copyif(Path('oracle/adapter/'+name+'.rs'),src/(name+'.rs'))
    for name,module in [('journal','values'),('refusal','fault')]:
        copyif(Path('oracle/adapter/'+module+'.rs'),src/name/(module+'.rs'))
    for name,change in [('state',state),('clock_arm',clock)]:
        path=src/(name+'.rs')
        path.write_text(change(path.read_text()))
    return root

CLOCK={
'lease(':'''        self.serial=state_k::ce_state_lease(self.serial,self.active).unwrap();
        assert_ne!(self.serial,0,"clock arm identities exhausted");
        self.active=true;
        self.serial''',
'commit_arrival(':'''        let bits=state_k::ce_state_max_arrival(self.last_arrival.map_or(0,|x|!x.to_bits()),arrival.map_or(0,|a|!a.ms().to_bits())).unwrap();
        self.last_arrival=(bits!=0).then(||f64::from_bits(!bits));''',
'set_captured_mode(':'''        self.timing.arm.selected=false;
        self.timing.arm.mode=[ClockMode::Default,ClockMode::Plain,ClockMode::Captured,ClockMode::Disabled][state_k::ce_state_mode(clock,shown).unwrap() as usize];
        self.receiver.captured=false;''',
'clock_selected(':'''        state_k::ce_clock_selected(self.timing.arm.selected,self.timing.clock.is_some()).unwrap()''',
'turns_from_mut(':'''        let start=state_k::ce_since(self.log.forgotten,from,self.log.turns.len().try_into().unwrap()).unwrap();
        &mut self.log.turns[start as usize..]''',
'refuses_raw_clock(':'''        state_k::ce_refuses_raw_clock(self.timing.arm.mode as u8,self.timing.arm.selected,self.timing.clock.is_some(),matches!(event,Event::Clock{..})).unwrap()''',
'capture_arm(':'''        if !state_k::ce_state_armed_mode(self.timing.arm.mode as u8).unwrap(){return None;}
        self.timing.arm.selected=true;
        self.internal_arm()''',
'check_wake(':'''        let status=self.receiver.epoch.check_construction(self.view.scene.session(),&arm.construction,|_|true).err().unwrap_or(Verdict::Accepted);
        let now=self.session.as_ref().map(Session::now);
        let code=state_k::ce_state_wake_status(self.timing.arm.mode as u8,status as u32,arm.owner,self.timing.arm.owner().unwrap_or_default(),now.is_some(),now.unwrap_or_default(),arm.time.at_ms,end).unwrap();
        if code==0 {Ok(())} else {Err(Verdict::ALL[code as usize])}''',
'post_at(':'''        if !state_k::ce_state_armed_mode(self.timing.arm.mode as u8).unwrap(){return Verdict::AppRefused;}
        self.sync_auth_fence();
        let v=state_k::ce_post_at(self.timing.arm.mode as u8,at_ms,self.clock_floor(),self.refuse_posted(&event).unwrap_or(Verdict::Accepted) as u32,self.queue.len() as u32).unwrap();
        if v!=Verdict::Queued as u32{return Verdict::ALL[v as usize];}
        self.push_input(event,false,false,Some(Arrival::try_from(at_ms).unwrap()),PostedOrder::Arrival)''',
'post_shown_at(':'''        let v=state_k::ce_post_shown_at(self.timing.arm.mode as u8,at_ms,self.clock_floor()).unwrap();
        if v!=0{return Verdict::ALL[v as usize];}
        self.queue_shown(identity,revision,generation,input.into(),Some(Arrival::try_from(at_ms).unwrap()))''',
'replay_event(':'''        let mut captured=0;
        let v=state_k::ce_replay_event(self.queue.len() as u32,matches!(event,Event::Shown{..}),&mut captured).unwrap();
        if v!=Verdict::Queued as u32 {return Verdict::ALL[v as usize];}
        let posted=self.push_input(event,false,captured!=0,arrival,PostedOrder::Replay);
        if posted==Verdict::Queued {self.run()} else {posted}''',
'replay_clock_step(':'''        let code=state_k::ce_replay_clock_step(self.timing.clock.is_some(),self.view.scene.session(),firing.arm.construction.session,self.session.is_some(),firing.step.is_some(),firing.arrival.map_or(0,|x|!x.ms().to_bits())).unwrap();
        if code!=0 {return Verdict::ALL[code as usize];}
        self.replay_single_clock_step(firing,firing.step.unwrap())''',
'post_worker_input(':'''        self.sync_auth_fence();
        let mut p=[0;5];
        let v=state_k::ce_post_worker_input(self.queue.len() as u32,self.refuse_posted(&event).unwrap_or(Verdict::Accepted) as u32,self.timing.clock.is_some(),self.clock_floor(),stamp.map_or(0,|x|!x.ms().to_bits()),&mut p).unwrap();
        if v==Verdict::QueueFull as u32{return Err(event);}
        if v!=Verdict::Queued as u32{return Ok(Verdict::ALL[v as usize]);}
        let order=[PostedOrder::Arrival,PostedOrder::Worker(f64::from_bits(p[2])),PostedOrder::Untimed][p[1] as usize];
        let arrival=if order==PostedOrder::Arrival {stamp} else {(p[0]!=0).then(||Arrival::try_from(f64::from_bits(!p[0])).unwrap())};
        Ok(self.push_input(event,false,false,arrival,order))''',
'finish_timed_arrival(':'''        let sample=self.timing.arm.turn_sample.take();
        let by=state_k::ce_finish_timed_arrival(committed,self.session.is_some(),sample.map_or(0,|t|!t.to_bits()),self.session.as_ref().map_or(0.,Session::now)).unwrap();
        if let Some(s)=self.session.as_mut(){
            if by>0. {let _=s.advance(by);}
            s.set_change_key(None);
        }''',
}
